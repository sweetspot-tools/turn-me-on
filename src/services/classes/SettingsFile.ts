import { isTauri } from "@tauri-apps/api/core";
import { save } from "@tauri-apps/plugin-dialog";
import { writeTextFile } from "@tauri-apps/plugin-fs";

const FILE_NAME = "turn-me-on-settings.json";

/** Asks where to save in the desktop app, whose webview ignores download links; downloads in a browser. */
export async function saveSettingsFile(text: string): Promise<void> {
    if (isTauri()) {
        const path = await save({ defaultPath: FILE_NAME, filters: [{ name: "Turn Me On settings", extensions: ["json"] }] });
        if (path) await writeTextFile(path, text);
        return;
    }

    const url = URL.createObjectURL(new Blob([text], { type: "application/json" }));
    const link = Object.assign(document.createElement("a"), { href: url, download: FILE_NAME });
    link.click();
    URL.revokeObjectURL(url);
}
