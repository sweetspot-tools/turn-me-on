import { existsSync } from "node:fs";
import { describe, expect, it } from "vitest";
import catalog from "../../../config/outboard";

describe("factory catalog", () => {
    // the build serves public/ from the root: a path that names it only works on the dev server
    it.each(catalog.filter((d) => d.logo).map((d) => [d.id, d.logo as string]))("%s has a logo that ships with the app", (_, logo) => {
        expect(logo.startsWith("/public/")).toBe(false);
        expect(existsSync("public" + logo)).toBe(true);
    });
});
