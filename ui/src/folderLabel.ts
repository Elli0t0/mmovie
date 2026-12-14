/** Human-readable label for a library location (no raw content:// URIs). */
export function folderLabel(loc: string): { name: string; sub: string } {
  if (!loc.startsWith("content://")) {
    return { name: loc.split("/").filter(Boolean).pop() ?? loc, sub: loc };
  }
  try {
    const id = decodeURIComponent(
      loc.split("/tree/")[1]?.split("/document/")[0] ?? "",
    );
    const [vol, path = ""] = id.split(":");
    const volume =
      vol === "primary" ? "Internal storage" : `SD card (${vol})`;
    const name = path.split("/").filter(Boolean).pop() ?? volume;
    return {
      name,
      sub: path
        ? `${volume} › ${path.split("/").filter(Boolean).join(" › ")}`
        : volume,
    };
  } catch {
    return { name: loc, sub: loc };
  }
}
