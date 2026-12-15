import { beforeEach, describe, expect, it, vi } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import TauriOutput, { listTauriOutputs } from "../classes/TauriOutput";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(() => Promise.resolve()) }));

describe("TauriOutput", () => {
    beforeEach(() => vi.mocked(invoke).mockClear());

    it("sends a control change as raw bytes on the given channel", () => {
        new TauriOutput("p1", "Synth").sendControlChange(7, 100, { channels: 3 });
        expect(invoke).toHaveBeenCalledWith("midi_send", { id: "p1", bytes: [0xb2, 7, 100] });
    });

    it("sends a program change as two bytes, once per channel", () => {
        new TauriOutput("p1", "Synth").sendProgramChange(5, { channels: [1, 16] });
        expect(invoke).toHaveBeenNthCalledWith(1, "midi_send", { id: "p1", bytes: [0xc0, 5] });
        expect(invoke).toHaveBeenNthCalledWith(2, "midi_send", { id: "p1", bytes: [0xcf, 5] });
    });

    it("lists the native ports as outputs", async () => {
        vi.mocked(invoke).mockResolvedValueOnce([{ id: "a", name: "Port A" }]);
        const outputs = await listTauriOutputs();
        expect(outputs.map((o) => [o.id, o.name])).toEqual([["a", "Port A"]]);
    });
});
