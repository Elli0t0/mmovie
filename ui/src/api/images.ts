import { appDataDir } from "@tauri-apps/api/path";
import { convertFileSrc } from "@tauri-apps/api/core";

let imagesDir = "";
export async function initImages() {
  imagesDir = `${(await appDataDir()).replace(/[\\/]+$/, "")}/images`;
}
/** Pure string work, no IPC. `rel` is e.g. "posters/abc.jpg". */
export function imageSrc(rel: string | null | undefined): string | null {
  return rel && imagesDir ? convertFileSrc(`${imagesDir}/${rel}`) : null;
}
/** Small backdrop for tiles; falls back to the full one via <img onError>. */
export const thumbOf = (rel: string | null | undefined) =>
  rel ? rel.replace(/^backdrops\//, "backdrops_sm/") : null;
