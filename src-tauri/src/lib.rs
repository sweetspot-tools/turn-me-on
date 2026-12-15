//! Desktop shell of Turn Me On. The native parts are the MIDI output (see
//! `src/services/classes/TauriOutput.ts`) and saving the settings file.

use std::collections::HashMap;
use std::sync::Mutex;

use midir::{MidiOutput, MidiOutputConnection, MidiOutputPort};

const CLIENT: &str = "Turn Me On";

/// Ports opened so far, by id: opened on the first message and then kept.
#[derive(Default)]
struct Connections(Mutex<HashMap<String, MidiOutputConnection>>);

#[derive(serde::Serialize)]
struct Port {
    id: String,
    name: String,
}

/// ALSA appends "client:port" numbers, which change from boot to boot: they are
/// dropped so a saved choice still finds its port. Equal names are numbered.
fn stable_names(names: Vec<String>) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    names
        .into_iter()
        .map(|name| {
            let base = match name.rsplit_once(' ') {
                Some((base, numbers))
                    if numbers.split_once(':').is_some_and(|(c, p)| {
                        c.parse::<u32>().is_ok() && p.parse::<u32>().is_ok()
                    }) =>
                {
                    base.to_owned()
                }
                _ => name,
            };
            let times = seen.entry(base.clone()).or_insert(0);
            *times += 1;
            if *times == 1 {
                base
            } else {
                format!("{base} ({times})")
            }
        })
        .collect()
}

/// The ports present now, each with its stable name.
fn ports(midi: &MidiOutput) -> Result<Vec<(String, MidiOutputPort)>, String> {
    let ports = midi.ports();
    let names = ports
        .iter()
        .map(|port| midi.port_name(port).map_err(|e| e.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(stable_names(names).into_iter().zip(ports).collect())
}

fn list_ports() -> Result<Vec<Port>, String> {
    let midi = MidiOutput::new(CLIENT).map_err(|e| e.to_string())?;
    Ok(ports(&midi)?
        .into_iter()
        .map(|(name, _)| Port { id: name.clone(), name })
        .collect())
}

#[tauri::command]
fn midi_outputs(connections: tauri::State<Connections>) -> Result<Vec<Port>, String> {
    // a replugged device needs a new connection
    connections.0.lock().map_err(|e| e.to_string())?.clear();
    list_ports()
}

#[tauri::command]
fn midi_send(
    connections: tauri::State<Connections>,
    id: String,
    bytes: Vec<u8>,
) -> Result<(), String> {
    let mut open = connections.0.lock().map_err(|e| e.to_string())?;
    send(&mut open, &id, &bytes)
}

fn send(
    open: &mut HashMap<String, MidiOutputConnection>,
    id: &str,
    bytes: &[u8],
) -> Result<(), String> {
    if !open.contains_key(id) {
        let midi = MidiOutput::new(CLIENT).map_err(|e| e.to_string())?;
        let (_, port) = ports(&midi)?
            .into_iter()
            .find(|(name, _)| name == id)
            .ok_or_else(|| format!("MIDI port {id} is not available"))?;
        let connection = midi.connect(&port, CLIENT).map_err(|e| e.to_string())?;
        open.insert(id.to_owned(), connection);
    }
    let sent = match open.get_mut(id) {
        Some(connection) => connection.send(bytes).map_err(|e| e.to_string()),
        None => Err(format!("MIDI port {id} is not open")),
    };
    // a failed port (unplugged device) is dropped, so the next message reopens it
    if sent.is_err() {
        open.remove(id);
    }
    sent
}

/// WebKitGTK stutters on Wayland with fractional scaling, so the app goes through
/// XWayland when there is one. Setting GDK_BACKEND overrides the choice.
#[cfg(any(target_os = "linux", test))]
fn prefers_xwayland(env: impl Fn(&str) -> Option<String>) -> bool {
    env("GDK_BACKEND").is_none() && env("WAYLAND_DISPLAY").is_some() && env("DISPLAY").is_some()
}

pub fn run() {
    #[cfg(target_os = "linux")]
    if prefers_xwayland(|name| std::env::var(name).ok()) {
        // SAFETY: first thing in main, before GTK or any thread
        unsafe { std::env::set_var("GDK_BACKEND", "x11") };
    }

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(Connections::default())
        .invoke_handler(tauri::generate_handler![midi_outputs, midi_send])
        .run(tauri::generate_context!())
        .expect("error while running Turn Me On");
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    use midir::MidiInput;
    use midir::os::unix::VirtualInput;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    #[ignore = "needs the ALSA sequencer: cargo test -- --ignored"]
    fn bytes_reach_a_listed_port() {
        let (tx, rx) = mpsc::channel();
        let _input = MidiInput::new("tmo-test")
            .unwrap()
            .create_virtual(
                "tmo-test-in",
                move |_, bytes, _| tx.send(bytes.to_vec()).unwrap(),
                (),
            )
            .unwrap();
        let port = list_ports()
            .unwrap()
            .into_iter()
            .find(|p| p.name.contains("tmo-test-in"))
            .expect("virtual port listed");

        send(&mut HashMap::new(), &port.id, &[0xb2, 7, 100]).unwrap();

        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), [0xb2, 7, 100]);
    }

    #[test]
    fn port_names_survive_renumbering_and_stay_unique() {
        let names = ["Synth MIDI 1 24:0", "Synth MIDI 1 28:0", "IAC Bus 1"];
        assert_eq!(
            stable_names(names.map(String::from).to_vec()),
            ["Synth MIDI 1", "Synth MIDI 1 (2)", "IAC Bus 1"]
        );
    }

    #[test]
    fn xwayland_only_on_wayland_with_an_x_server_and_no_explicit_choice() {
        let with = |names: &'static [&str]| {
            prefers_xwayland(move |n| names.contains(&n).then(|| "1".to_owned()))
        };
        assert!(with(&["WAYLAND_DISPLAY", "DISPLAY"]));
        assert!(!with(&["WAYLAND_DISPLAY"]));
        assert!(!with(&["DISPLAY"]));
        assert!(!with(&["WAYLAND_DISPLAY", "DISPLAY", "GDK_BACKEND"]));
    }

    #[test]
    fn unknown_port_is_an_error() {
        assert!(send(&mut HashMap::new(), "no-such-port", &[0xc0, 1]).is_err());
    }
}
