import type { ChannelRange, IDeviceConfig } from "@/services/types/devices";

export interface IRackEntry {
    id: string;
    channel: ChannelRange;
    /** id of the chosen output, if any */
    output?: string;
    /** controller values by label, only the ones that were touched */
    values?: Record<string, number>;
}

/**
 * The file a user exports to carry a setup to another instance. It holds only what
 * the user made: the factory catalog (config/outboard.ts) is part of the app.
 */
export interface ISettings {
    devices: IDeviceConfig[];
    rack: IRackEntry[];
}

const APP = "turn-me-on";
const VERSION = 1;

export function serializeSettings(settings: ISettings): string {
    return JSON.stringify({ app: APP, version: VERSION, ...settings }, null, 2);
}

function isDevice(device: Partial<IDeviceConfig> | undefined): boolean {
    const controllers = device?.controllers;
    return (
        typeof device?.id === "string" &&
        typeof device.label === "string" &&
        [controllers?.lcds, controllers?.toggles, controllers?.rotaries].every(Array.isArray)
    );
}

function isRackEntry(entry: Partial<IRackEntry> | undefined): boolean {
    return typeof entry?.id === "string" && Number.isInteger(entry.channel) && entry.channel! >= 1 && entry.channel! <= 16;
}

/** Throws on anything that is not a settings file this version can read. */
export function parseSettings(text: string): ISettings {
    const raw = JSON.parse(text);
    if (raw?.app !== APP) throw new Error("This is not a Turn Me On settings file");
    if (raw.version !== VERSION) throw new Error(`Settings version ${raw.version} is not supported`);

    const { devices, rack } = raw;
    if (!Array.isArray(devices) || !devices.every(isDevice) || !Array.isArray(rack) || !rack.every(isRackEntry)) {
        throw new Error("The settings file is incomplete or damaged");
    }

    return { devices, rack };
}
