// RustCatch Video Floating Bar (UI-09): binds to active <video> element and canonical watch/shorts URL
(() => {
  function attachFloatingButton(videoEl) {
    if (videoEl.dataset.rustcatchBound === "true") return;
    videoEl.dataset.rustcatchBound = "true";

    const btn = document.createElement("button");
    btn.type = "button";
    btn.textContent = "↓ RustCatch";
    Object.assign(btn.style, {
      position: "fixed",
      zIndex: "2147483647",
      display: "none",
      padding: "4px 9px",
      background: "#1b6ac9",
      color: "#ffffff",
      border: "1px solid #0f4c96",
      borderRadius: "4px",
      fontSize: "12px",
      fontFamily: "sans-serif",
      cursor: "pointer",
      boxShadow: "0 2px 6px rgba(0,0,0,0.25)"
    });
    document.documentElement.appendChild(btn);

    function positionBtn() {
      const rect = videoEl.getBoundingClientRect();
      if (rect.width < 200 || rect.height < 120) {
        btn.style.display = "none";
        return false;
      }
      btn.style.top = `${Math.max(8, rect.top + 8)}px`;
      btn.style.left = `${Math.max(8, rect.right - 102)}px`;
      return true;
    }

    let hideTimer = null;
    const show = () => {
      if (hideTimer) clearTimeout(hideTimer);
      if (positionBtn()) btn.style.display = "block";
    };
    const scheduleHide = () => {
      hideTimer = setTimeout(() => {
        btn.style.display = "none";
      }, 600);
    };

    videoEl.addEventListener("mouseenter", show);
    videoEl.addEventListener("mouseleave", scheduleHide);
    btn.addEventListener("mouseenter", show);
    btn.addEventListener("mouseleave", scheduleHide);
    btn.addEventListener("click", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      chrome.runtime.sendMessage({
        type: "rustcatch.download_video",
        srcUrl: videoEl.currentSrc || videoEl.src || null,
        pageUrl: location.href
      });
      btn.textContent = "已发送 ✓";
      setTimeout(() => {
        btn.textContent = "↓ RustCatch";
      }, 1500);
    });
  }

  function scanVideos() {
    document.querySelectorAll("video").forEach(attachFloatingButton);
  }
  scanVideos();
  const obs = new MutationObserver(scanVideos);
  if (document.documentElement) {
    obs.observe(document.documentElement, { childList: true, subtree: true });
  }
})();
