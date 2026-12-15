//! Desktop shell of Turn Me On. The native parts are the MIDI output (see
//! `src/services/classes/TauriOutput.ts`) and saving the settings file.

use std::collections::HashMap;
use std::sync::Mutex;

use midir::{MidiOutput, MidiOutputConnection};

const CLIENT: &str = "Turn Me On";

/// Ports opened so far, by id: opened on the first message and then kept.
#[derive(Default)]
struct Connections(Mutex<HashMap<String, MidiOutputConnection>>);

#[derive(serde::Serialize)]
struct Port {
    id: String,
    name: String,
}

#[tauri::command]
fn midi_outputs() -> Result<Vec<Port>, String> {
    let midi = MidiOutput::new(CLIENT).map_err(|e| e.to_string())?;
    midi.ports()
        .iter()
        .map(|port| {
            Ok(Port {
                id: port.id(),
                name: midi.port_name(port).map_err(|e| e.to_string())?,
            })
        })
        .collect()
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
        let port = midi
            .find_port_by_id(id)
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

pub fn run() {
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
        let port = midi_outputs()
            .unwrap()
            .into_iter()
            .find(|p| p.name.contains("tmo-test-in"))
            .expect("virtual port listed");

        send(&mut HashMap::new(), &port.id, &[0xb2, 7, 100]).unwrap();

        assert_eq!(rx.recv_timeout(Duration::from_secs(2)).unwrap(), [0xb2, 7, 100]);
    }

    #[test]
    fn unknown_port_is_an_error() {
        assert!(send(&mut HashMap::new(), "no-such-port", &[0xc0, 1]).is_err());
    }
}
