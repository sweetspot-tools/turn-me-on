import { invoke } from "@tauri-apps/api/core";
import type { IOutputPort, IOutputPortOptions } from "@/services/types/devices";
import { sealed } from "@/services/decorators";

/**
 * MIDI output of the desktop app: the system webview has no WebMIDI on Linux and
 * macOS, so the bytes go to the native side (src-tauri), which talks to the port.
 */
@sealed
export default class TauriOutput implements IOutputPort {
    public constructor(
        public readonly id: string,
        public readonly name: string
    ) {}

    public sendControlChange(note: number, velocity: number, options: IOutputPortOptions): void {
        this._send(0xb0, [note, velocity], options);
    }

    public sendProgramChange(note: number, options: IOutputPortOptions): void {
        this._send(0xc0, [note], options);
    }

    private _send(status: number, data: number[], { channels }: IOutputPortOptions): void {
        for (const channel of Array.isArray(channels) ? channels : [channels]) {
            invoke("midi_send", { id: this.id, bytes: [status | (channel - 1), ...data] }).catch((err) => {
                console.error("[TauriOutput] send failed:", err);
            });
        }
    }
}

export async function listTauriOutputs(): Promise<TauriOutput[]> {
    const ports = await invoke<{ id: string; name: string }[]>("midi_outputs");
    return ports.map((port) => new TauriOutput(port.id, port.name));
}
