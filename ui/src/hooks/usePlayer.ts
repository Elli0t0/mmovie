import { useQueryClient } from "@tanstack/react-query";
import { androidPlay, api, isAndroid } from "../api";
import { toast } from "../components/toast";

export function usePlayer() {
  const qc = useQueryClient();
  return async (fileId: number, progressSeconds = 0) => {
    try {
      if (!isAndroid) { await api.playFile(fileId); return; }
      const [location, settings] = await Promise.all([
        androidPlay.fileLocation(fileId),
        api.getSettings(),
      ]);
      await androidPlay.play(
        location,
        settings.player_android_package ?? "",
        Math.max(0, progressSeconds - 5) * 1000,
      );
      toast.action("Finished watching?", "Mark watched", () =>
        api.setFileWatched(fileId, true).then(() => {
          qc.invalidateQueries({ queryKey: ["details"] });
          qc.invalidateQueries({ queryKey: ["titles"] });
          qc.invalidateQueries({ queryKey: ["home"] });
          qc.invalidateQueries({ queryKey: ["continue"] });
        }),
      );
    } catch (e) {
      toast.error(`Playback failed: ${e}`);
    }
  };
}
