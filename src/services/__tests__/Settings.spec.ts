import { describe, expect, it } from "vitest";
import { parseSettings, serializeSettings } from "../classes/Settings";

const device = { id: "d1", label: "D1", category: "x", stock: false, controllers: { lcds: [], toggles: [], rotaries: [] } };
const file = (content: object) => JSON.stringify({ app: "turn-me-on", version: 1, devices: [], rack: [], ...content });

describe("Settings file", () => {
    it("round-trips the user's devices and rack", () => {
        const settings = { devices: [device], rack: [{ id: "d1", channel: 3, values: { gain: 90 } }] };
        const text = serializeSettings(settings);
        expect(JSON.parse(text)).toMatchObject({ app: "turn-me-on", version: 1 });
        expect(parseSettings(text)).toEqual(settings);
    });

    it.each([
        ["not JSON", "nope"],
        ["another app", file({ app: "other" })],
        ["a newer version", file({ version: 2 })],
        ["a missing list", file({ rack: undefined })],
        ["a device without controllers", file({ devices: [{ id: "a", label: "A" }] })],
        ["a rack entry without id", file({ rack: [{ channel: 1 }] })],
        ["a channel out of range", file({ rack: [{ id: "a", channel: 17 }] })],
    ])("rejects %s", (_, text) => {
        expect(() => parseSettings(text)).toThrow();
    });
});
