import { beforeEach, describe, expect, it } from "vitest";
import { createPinia, setActivePinia } from "pinia";
import { useRack } from "../useRack";
import Outboard from "@/services/classes/Outboard";

const ids = (store: ReturnType<typeof useRack>) =>
    [...store.rackDevices, ...Object.values(store.availableDevices).flat()].map((d) => d.id).sort();

async function newInstance() {
    setActivePinia(createPinia());
    const store = useRack();
    await store.init();
    return store;
}

describe("device choices", () => {
    it("survive a restart, which rebuilds each device from its saved form", async () => {
        const store = await newInstance();
        const device = store.device("piranha")!;
        device.channel = 7;
        device.outputId = "Synth MIDI 1";

        const restored = new Outboard(JSON.parse(JSON.stringify(device.toJSON())));

        expect([restored.channel, restored.outputId]).toEqual([7, "Synth MIDI 1"]);
    });
});

describe("useRack", () => {
    beforeEach(() => setActivePinia(createPinia()));

    it("keeps the devices already there when initialised again, as after a restart", async () => {
        const store = await newInstance();
        store.addDeviceToStore(store.createNewDevice());
        const before = ids(store);

        await store.init();

        expect(ids(store)).toEqual(before);
    });

    it("exports nothing of the factory catalog while the user has changed nothing", async () => {
        const store = await newInstance();

        expect(JSON.parse(store.exportSettings())).toMatchObject({ devices: [], rack: [] });
    });

    it("moves a setup to another instance through the exported file", async () => {
        const first = await newInstance();
        const custom = first.createNewDevice();
        first.addDeviceToRack(custom);
        first.moveDeviceToRack(first.device("piranha")!, 1);
        first.rackDevice("piranha")!.channel = 5;
        first.rackDevice("piranha")!.outputId = "Synth MIDI 1";
        first.rackDevice("piranha")!.getController("fx")!.value = 127;
        const text = first.exportSettings();

        const second = await newInstance();
        second.importSettings(text);

        expect(second.rackDevices.map((d) => d.id)).toEqual([custom.id, "piranha"]);
        expect(second.rackDevice("piranha")!.channel).toBe(5);
        expect(second.rackDevice("piranha")!.outputId).toBe("Synth MIDI 1");
        expect(second.rackDevice("piranha")!.getController("fx")!.value).toBe(127);
        expect(ids(second)).toEqual(ids(first));
    });

    it("changes nothing when the rack names a device that does not exist", async () => {
        const store = await newInstance();
        store.moveDeviceToRack(store.device("piranha")!, 0);
        const text = JSON.stringify({ app: "turn-me-on", version: 1, devices: [], rack: [{ id: "ghost", channel: 1 }] });

        expect(() => store.importSettings(text)).toThrow();
        expect(store.rackDevices.map((d) => d.id)).toEqual(["piranha"]);
    });
});
