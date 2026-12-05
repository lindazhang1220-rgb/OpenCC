import { getCurrentTrackInfo } from "./catalog.js";
import { requestTakesReload } from "./capture/takeLanes.js";

const client = globalThis.crypto?.randomUUID?.().replaceAll("-", "");
if (client && ["127.0.0.1", "localhost", "[::1]"].includes(window.location.hostname)) {
  let lastSong = null;
  let lastImport = null;
  let busy = false;
  const observe = async () => {
    if (busy) return;
    const song = getCurrentTrackInfo()?.id ?? "closed";
    if (song === "closed" && lastSong === null) return;
    busy = true;
    try {
      const response = await fetch("/api/opencc/studio/" + client + "/" + song, { method: "POST" });
      if (!response.ok) return;
      const { applied } = await response.json();
      if (song === lastSong && applied && applied !== lastImport && getCurrentTrackInfo()?.id === song) {
        requestTakesReload(song);
      }
      lastSong = song === "closed" ? null : song;
      lastImport = applied;
    } catch {
      // The receiver is only installed in the desktop backend.
    } finally {
      busy = false;
    }
  };
  setInterval(observe, 1800);
}
