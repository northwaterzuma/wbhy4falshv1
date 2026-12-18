// RustCatch IDM-Style Video Floating Bar (UI-09):
// Anchors a clean floating bar to the largest visible <video> in the viewport
// without relying on <video> mouseenter (which is blocked by transparent player overlays
// on YouTube Watch/Shorts, Bilibili, etc.).
(() => {
  const BAR_ID = "rustcatch-idm-floating-bar";
  const dismissedUrls = new Set();
  let lastPageUrl = location.href;
  let barEl = null;
  let dlBtn = null;
  let statusResetTimer = null;

  function ensureBar() {
    if (barEl && document.documentElement && document.documentElement.contains(barEl)) {
      return barEl;
    }
    barEl = document.createElement("div");
    barEl.id = BAR_ID;
    Object.assign(barEl.style, {
      position: "fixed",
      zIndex: "2147483647",
      display: "none",
      alignItems: "center",
      gap: "4px",
      padding: "2px",
      background: "rgba(255, 255, 255, 0.96)",
      border: "1px solid #0f4c96",
      borderRadius: "4px",
      boxShadow: "0 2px 10px rgba(0, 0, 0, 0.28)",
      fontFamily: "system-ui, -apple-system, 'Segoe UI', sans-serif",
      pointerEvents: "auto",
      userSelect: "none"
    });

    dlBtn = document.createElement("button");
    dlBtn.type = "button";
    dlBtn.textContent = "↓ 用 RustCatch 下载";
    Object.assign(dlBtn.style, {
      padding: "4px 9px",
      background: "#1b6ac9",
      color: "#ffffff",
      border: "none",
      borderRadius: "3px",
      fontSize: "12px",
      fontWeight: "600",
      lineHeight: "16px",
      cursor: "pointer",
      whiteSpace: "nowrap"
    });

    const closeBtn = document.createElement("button");
    closeBtn.type = "button";
    closeBtn.textContent = "×";
    closeBtn.title = "在此视频页暂不显示";
    Object.assign(closeBtn.style, {
      padding: "3px 6px",
      background: "transparent",
      color: "#4a5568",
      border: "none",
      borderRadius: "3px",
      fontSize: "13px",
      fontWeight: "700",
      lineHeight: "16px",
      cursor: "pointer"
    });

    closeBtn.addEventListener("click", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      dismissedUrls.add(location.href);
      barEl.style.display = "none";
    });

    dlBtn.addEventListener("click", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      const targetVideo = findBestVisibleVideo();
      const srcUrl = targetVideo ? (targetVideo.currentSrc || targetVideo.src || null) : null;
      if (statusResetTimer) {
        clearTimeout(statusResetTimer);
        statusResetTimer = null;
      }
      dlBtn.textContent = "正在唤起 RustCatch...";
      dlBtn.style.background = "#1b6ac9";
      chrome.runtime.sendMessage(
        {
          type: "rustcatch.download_video",
          srcUrl,
          pageUrl: location.href,
          title: document.title || "",
          promptDialog: true
        },
        (res) => {
          if (chrome.runtime.lastError || !res || !res.ok) {
            dlBtn.textContent = "请先在 RustCatch 注册插件";
            dlBtn.style.background = "#c53030";
          } else if (res.prompted) {
            dlBtn.textContent = "已弹出下载框 ✓";
            dlBtn.style.background = "#1e7e34";
          } else {
            dlBtn.textContent = "已加入下载队列 ✓";
            dlBtn.style.background = "#1e7e34";
          }
          statusResetTimer = setTimeout(() => {
            dlBtn.textContent = "↓ 用 RustCatch 下载";
            dlBtn.style.background = "#1b6ac9";
          }, 2200);
        }
      );
    });

    barEl.appendChild(dlBtn);
    barEl.appendChild(closeBtn);
    (document.documentElement || document.body).appendChild(barEl);
    return barEl;
  }

  function findBestVisibleVideo() {
    const videos = document.querySelectorAll("video");
    let best = null;
    let bestArea = 0;
    const vw = window.innerWidth || document.documentElement.clientWidth || 0;
    const vh = window.innerHeight || document.documentElement.clientHeight || 0;

    for (const v of videos) {
      const rect = v.getBoundingClientRect();
      if (rect.width < 180 || rect.height < 100) continue;
      if (rect.bottom <= 0 || rect.right <= 0 || rect.top >= vh || rect.left >= vw) continue;
      const cs = window.getComputedStyle(v);
      if (cs.display === "none" || cs.visibility === "hidden" || parseFloat(cs.opacity) === 0) {
        continue;
      }
      const visW = Math.min(rect.right, vw) - Math.max(rect.left, 0);
      const visH = Math.min(rect.bottom, vh) - Math.max(rect.top, 0);
      const area = visW * visH;
      if (area > bestArea) {
        bestArea = area;
        best = v;
      }
    }
    return best;
  }

  function updateFloatingBar() {
    if (location.href !== lastPageUrl) {
      lastPageUrl = location.href;
    }
    if (!document.documentElement) return;
    if (document.fullscreenElement || dismissedUrls.has(location.href)) {
      if (barEl) barEl.style.display = "none";
      return;
    }
    const video = findBestVisibleVideo();
    if (!video) {
      if (barEl) barEl.style.display = "none";
      return;
    }
    const bar = ensureBar();
    const rect = video.getBoundingClientRect();
    const vw = window.innerWidth || document.documentElement.clientWidth || 1280;
    const barWidth = 178;
    const top = Math.max(8, Math.min(rect.top + 8, (window.innerHeight || 720) - 40));
    const left = Math.max(8, Math.min(rect.right - barWidth - 8, vw - barWidth - 8));
    bar.style.top = `${Math.round(top)}px`;
    bar.style.left = `${Math.round(left)}px`;
    bar.style.display = "inline-flex";
  }

  updateFloatingBar();
  const obs = new MutationObserver(updateFloatingBar);
  if (document.documentElement) {
    obs.observe(document.documentElement, { childList: true, subtree: true });
  }
  window.addEventListener("scroll", updateFloatingBar, { passive: true });
  window.addEventListener("resize", updateFloatingBar, { passive: true });
  document.addEventListener("fullscreenchange", updateFloatingBar);
  setInterval(updateFloatingBar, 600);
})();
