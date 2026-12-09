import { addTrackToLibrary, getCurrentTrackInfo, openTrackInStudio } from "./catalog.js";
import { requestTakesReload } from "./capture/takeLanes.js";

const client = globalThis.crypto?.randomUUID?.().replaceAll("-", "");
if (client && ["127.0.0.1", "localhost", "[::1]"].includes(window.location.hostname)) {
  const studio = document.querySelector(".daw-brand");
  const launch = document.createElement("button");
  launch.type = "button";
  launch.className = "daw-upload-btn";
  launch.style.width = "auto";
  launch.style.paddingInline = "10px";
  launch.textContent = "OpenCC";
  const launchStatus = document.createElement("span");
  launchStatus.setAttribute("role", "status");
  launch.addEventListener("click", async () => {
    launch.disabled = true;
    launchStatus.textContent = "";
    try {
      const response = await fetch("/api/opencc/launch", {
        method: "POST",
        headers: { "X-OpenCC-Studio": "1" },
      });
      if (!response.ok) throw new Error("OpenCC launch failed");
    } catch {
      launchStatus.textContent = "Could not open OpenCC.";
    } finally {
      launch.disabled = false;
    }
  });
  let lastSong = null;
  let lastImport = null;
  let busy = false;
  const observe = async () => {
    if (busy) return;
    const song = getCurrentTrackInfo()?.id ?? "closed";

    busy = true;
    try {
      const response = await fetch("/api/opencc/studio/" + client + "/" + song, { method: "POST" });
      if (!response.ok) return;
      const { applied, created, opencc } = await response.json();
      if (studio && opencc && !launch.isConnected) studio.after(launch, launchStatus);
      if (!opencc && launch.isConnected) {
        launch.remove();
        launchStatus.remove();
      }
      if (song === lastSong && applied && applied !== lastImport && getCurrentTrackInfo()?.id === song) {
        requestTakesReload(song);
      }
      if (created && song === "closed" && !getCurrentTrackInfo()) {
        addTrackToLibrary({ ...created, status: "done" });
        await openTrackInStudio(created.id);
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
