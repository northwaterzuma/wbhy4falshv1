// RustCatch IDM-Style Video Floating Bar + Quality Dropdown (UI-09):
// Anchors a floating bar to the largest visible <video> (including Shadow DOM / <bwp-video> /
// Weibo poster wraps) and pops an IDM-style resolution picker on click.
(() => {
  const BAR_ID = "rustcatch-idm-floating-bar";
  const MENU_ID = "rustcatch-idm-quality-menu";
  const dismissedUrls = new Set();
  const PRESET_OPTIONS = [
    { label: "★ 最高画质 (自动最佳)", maxHeight: null, formatId: null, audioOnly: false },
    { label: "4K 超清 (2160p 上限)", maxHeight: 2160, formatId: null, audioOnly: false },
    { label: "2K 高清 (1440p 上限)", maxHeight: 1440, formatId: null, audioOnly: false },
    { label: "1080p 全高清", maxHeight: 1080, formatId: null, audioOnly: false },
    { label: "720p 高清", maxHeight: 720, formatId: null, audioOnly: false },
    { label: "480p 标清", maxHeight: 480, formatId: null, audioOnly: false },
    { label: "360p 流畅", maxHeight: 360, formatId: null, audioOnly: false },
    { label: "仅音频 (最佳音质)", maxHeight: null, formatId: null, audioOnly: true }
  ];

  let lastPageUrl = location.href;
  let barEl = null;
  let menuEl = null;
  let dlBtn = null;
  let statusResetTimer = null;
  let menuOpen = false;
  let cachedFormatsUrl = null;
  let cachedFormats = null;
  let probeStatusText = "";
  let probeSeq = 0;
  let hoveredTarget = null;
  let hoverUpdateScheduled = false;

  const CANDIDATE_SELECTORS =
    "video, bwp-video, .wbpv-video-wrap, .wbpv-tech, .wbpv-poster, .video-js, .vue-video-player, .bpx-player-video-area";
  const WEIBO_CONTAINER_SELECTORS =
    '[class*="VideoBox"], [class*="FeedVideo"], [class*="video_box"], [class*="card-video"], [class*="media-video"], [class*="video-player"]';

  function isWeiboHost() {
    const h = (location.hostname || "").toLowerCase();
    return h === "weibo.com" || h.endsWith(".weibo.com") || h === "video.weibo.com";
  }

  function triggerDownload(meta, qualityOpt) {
    closeMenu();
    if (statusResetTimer) {
      clearTimeout(statusResetTimer);
      statusResetTimer = null;
    }
    dlBtn.textContent = "正在唤起 RustCatch...";
    dlBtn.title = "";
    dlBtn.style.background = "#1b6ac9";
    chrome.runtime.sendMessage(
      {
        type: "rustcatch.download_video",
        srcUrl: meta ? meta.srcUrl : null,
        videoPageUrl: meta ? meta.videoPageUrl : null,
        postPageUrl: meta ? meta.postPageUrl : null,
        pageUrl: location.href,
        title: document.title || "",
        promptDialog: true,
        maxHeight: qualityOpt ? qualityOpt.maxHeight : null,
        formatId: qualityOpt ? qualityOpt.formatId : null,
        audioOnly: Boolean(qualityOpt && qualityOpt.audioOnly),
        qualityLabel: qualityOpt ? qualityOpt.label : null
      },
      (res) => {
        if (chrome.runtime.lastError || !res || !res.ok) {
          const reason =
            (chrome.runtime.lastError && chrome.runtime.lastError.message) ||
            (res && res.error) ||
            "请先在 RustCatch 注册扩展 ID";
          if (res && res.userHint) {
            dlBtn.textContent = res.userHint;
            dlBtn.title = reason;
            dlBtn.style.background = "#b7791f";
          } else if (
            /native messaging host|disconnected|unreachable|forbidden|not found|exited/i.test(
              reason
            )
          ) {
            dlBtn.textContent = "请先在 RustCatch 注册插件";
            dlBtn.title = reason;
            dlBtn.style.background = "#c53030";
          } else {
            dlBtn.textContent = `失败: ${String(reason).slice(0, 22)}`;
            dlBtn.title = reason;
            dlBtn.style.background = "#c53030";
          }
        } else if (res.prompted) {
          dlBtn.textContent = "已弹出下载框 ✓";
          dlBtn.style.background = "#1e7e34";
        } else {
          dlBtn.textContent = "已加入下载队列 ✓";
          dlBtn.style.background = "#1e7e34";
        }
        statusResetTimer = setTimeout(() => {
          dlBtn.textContent = "↓ 用 RustCatch 下载 ▾";
          dlBtn.style.background = "#1b6ac9";
        }, 2400);
      }
    );
  }

  function ensureMenu() {
    if (menuEl && document.documentElement && document.documentElement.contains(menuEl)) {
      return menuEl;
    }
    menuEl = document.createElement("div");
    menuEl.id = MENU_ID;
    Object.assign(menuEl.style, {
      position: "fixed",
      zIndex: "2147483647",
      display: "none",
      flexDirection: "column",
      minWidth: "240px",
      maxWidth: "320px",
      maxHeight: "340px",
      overflowY: "auto",
      padding: "4px",
      background: "#ffffff",
      border: "1px solid #0f4c96",
      borderRadius: "6px",
      boxShadow: "0 6px 22px rgba(0, 0, 0, 0.28)",
      fontFamily: "system-ui, -apple-system, 'Segoe UI', sans-serif",
      fontSize: "12px",
      color: "#1a202c",
      pointerEvents: "auto"
    });
    (document.documentElement || document.body).appendChild(menuEl);
    return menuEl;
  }

  function closeMenu() {
    menuOpen = false;
    if (menuEl) {
      menuEl.style.display = "none";
    }
  }

  function renderMenuItems(meta) {
    const menu = ensureMenu();
    while (menu.firstChild) {
      menu.removeChild(menu.firstChild);
    }

    const header = document.createElement("div");
    header.textContent = probeStatusText || "选择下载分辨率";
    Object.assign(header.style, {
      padding: "5px 8px",
      fontSize: "11px",
      color: "#4a5568",
      borderBottom: "1px solid #e2e8f0",
      marginBottom: "3px"
    });
    menu.appendChild(header);

    const bestItem = createMenuButton(PRESET_OPTIONS[0], () => triggerDownload(meta, PRESET_OPTIONS[0]));
    menu.appendChild(bestItem);

    const sep = document.createElement("div");
    Object.assign(sep.style, { height: "1px", background: "#edf2f7", margin: "3px 0" });
    menu.appendChild(sep);

    const list =
      cachedFormatsUrl === (meta.videoPageUrl || location.href) &&
      Array.isArray(cachedFormats) &&
      cachedFormats.length > 0
        ? cachedFormats.map((f) => ({
            label: f.label,
            maxHeight: f.height || null,
            formatId: f.format_id || null,
            audioOnly: Boolean(f.is_audio_only)
          }))
        : PRESET_OPTIONS.slice(1);

    for (const opt of list) {
      menu.appendChild(createMenuButton(opt, () => triggerDownload(meta, opt)));
    }
  }

  function createMenuButton(opt, onClick) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.textContent = opt.label;
    Object.assign(btn.style, {
      display: "block",
      width: "100%",
      textAlign: "left",
      padding: "6px 9px",
      background: "transparent",
      color: "#1a202c",
      border: "none",
      borderRadius: "4px",
      fontSize: "12px",
      fontWeight: opt.maxHeight === null && !opt.audioOnly ? "600" : "500",
      cursor: "pointer",
      whiteSpace: "nowrap",
      overflow: "hidden",
      textOverflow: "ellipsis"
    });
    btn.addEventListener("mouseenter", () => {
      btn.style.background = "#ebf4ff";
      btn.style.color = "#0f4c96";
    });
    btn.addEventListener("mouseleave", () => {
      btn.style.background = "transparent";
      btn.style.color = "#1a202c";
    });
    btn.addEventListener("click", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      onClick();
    });
    return btn;
  }

  function positionMenu() {
    if (!barEl || !menuEl || !menuOpen) return;
    const barRect = barEl.getBoundingClientRect();
    const vw = window.innerWidth || document.documentElement.clientWidth || 1280;
    const vh = window.innerHeight || document.documentElement.clientHeight || 720;
    const menuW = Math.min(300, Math.max(240, menuEl.offsetWidth || 250));
    const left = Math.max(8, Math.min(barRect.left, vw - menuW - 8));
    const spaceBelow = vh - barRect.bottom - 12;
    if (spaceBelow >= 200 || spaceBelow >= barRect.top) {
      menuEl.style.top = `${Math.round(barRect.bottom + 4)}px`;
    } else {
      const estH = Math.min(320, menuEl.offsetHeight || 260);
      menuEl.style.top = `${Math.max(8, Math.round(barRect.top - estH - 4))}px`;
    }
    menuEl.style.left = `${Math.round(left)}px`;
  }

  function openMenuWithProbe(meta) {
    const targetPage = meta.videoPageUrl || location.href;
    menuOpen = true;
    const hasFreshFormats =
      cachedFormatsUrl === targetPage && Array.isArray(cachedFormats) && cachedFormats.length > 0;
    probeStatusText = hasFreshFormats
      ? `已获取 ${cachedFormats.length} 档真实清晰度（点击即可下载）`
      : "正在探测可用分辨率（下方预设可直接点选）...";

    const menu = ensureMenu();
    renderMenuItems(meta);
    menu.style.display = "flex";
    positionMenu();

    if (hasFreshFormats) return;
    const mySeq = ++probeSeq;
    chrome.runtime.sendMessage(
      {
        type: "rustcatch.probe_formats",
        pageUrl: location.href,
        videoPageUrl: meta.videoPageUrl || null,
        srcUrl: (meta.srcUrl && !meta.srcUrl.startsWith("blob:")) ? meta.srcUrl : null
      },
      (res) => {
        if (chrome.runtime.lastError) {
          if (mySeq === probeSeq && menuOpen) {
            probeStatusText = "预设分辨率（未连接或站点受限）";
            renderMenuItems(meta);
            positionMenu();
          }
          return;
        }
        if (mySeq !== probeSeq) return;
        if (res && res.ok && Array.isArray(res.formats) && res.formats.length > 0) {
          cachedFormatsUrl = targetPage;
          cachedFormats = res.formats;
          probeStatusText = `已获取 ${res.formats.length} 档真实清晰度`;
        } else {
          probeStatusText = (res && res.error)
            ? `预设分辨率（探测提示: ${String(res.error).slice(0, 28)}）`
            : "选择预设分辨率";
        }
        if (menuOpen) {
          renderMenuItems(meta);
          positionMenu();
        }
      }
    );
  }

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
    dlBtn.textContent = "↓ 用 RustCatch 下载 ▾";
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
      closeMenu();
      barEl.style.display = "none";
    });

    dlBtn.addEventListener("click", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (menuOpen) {
        closeMenu();
        return;
      }
      const targetEl = findBestVisibleVideo();
      const meta = extractVideoMetadata(targetEl);
      openMenuWithProbe(meta);
    });

    barEl.appendChild(dlBtn);
    barEl.appendChild(closeBtn);
    (document.documentElement || document.body).appendChild(barEl);
    return barEl;
  }

  function collectCandidateElements(root, depth, out, seen) {
    if (!root || depth > 6) return;
    if (!seen) seen = new Set();
    if (root.querySelectorAll) {
      const vw = window.innerWidth || document.documentElement.clientWidth || 1280;
      const vh = window.innerHeight || document.documentElement.clientHeight || 720;
      const direct = root.querySelectorAll(CANDIDATE_SELECTORS);
      for (const el of direct) {
        if (!seen.has(el)) {
          seen.add(el);
          out.push(el);
        }
      }
      if (isWeiboHost()) {
        const wbDirect = root.querySelectorAll(WEIBO_CONTAINER_SELECTORS);
        for (const el of wbDirect) {
          if (seen.has(el)) continue;
          const r = el.getBoundingClientRect();
          if (r.width > vw * 0.95 && r.height > vh * 0.92) continue;
          if (
            el.querySelector &&
            !el.querySelector('video, img, canvas, svg, [class*="play"]')
          ) {
            continue;
          }
          seen.add(el);
          out.push(el);
        }
      }
      const all = root.querySelectorAll("*");
      for (const el of all) {
        if (el.shadowRoot) {
          collectCandidateElements(el.shadowRoot, depth + 1, out, seen);
        }
      }
    }
  }

  function isElementHidden(el) {
    const cs = window.getComputedStyle(el);
    return cs.display === "none" || cs.visibility === "hidden";
  }

  function extractVideoMetadata(targetEl) {
    let srcUrl = null;
    let videoPageUrl = null;
    let postPageUrl = null;
    if (targetEl) {
      const videoEl =
        targetEl.tagName === "VIDEO"
          ? targetEl
          : (targetEl.querySelector && targetEl.querySelector("video")) || null;
      if (videoEl) {
        const sourceEl = videoEl.querySelector && videoEl.querySelector("source[src]");
        srcUrl = videoEl.currentSrc || videoEl.src || (sourceEl && sourceEl.src) || null;
      }
      const card =
        targetEl.closest(
          'article, [role="article"], [class*="Feed_body"], [class*="wbpro-feed"], [class*="Feed"], [class*="card"]'
        ) || targetEl.parentElement;
      if (card && card.querySelectorAll) {
        const anchors = card.querySelectorAll("a[href]");
        for (const a of anchors) {
          const href = a.href || "";
          if (
            href.includes("/tv/show/") ||
            href.includes("video.weibo.com") ||
            href.includes("/video/BV") ||
            href.includes("/watch?v=") ||
            href.includes("/shorts/")
          ) {
            videoPageUrl = href;
            break;
          }
          if (
            !postPageUrl &&
            /^https?:\/\/(?:www\.)?weibo\.com\/(?:\d+\/[A-Za-z0-9]{6,}|detail\/\d+)/i.test(href)
          ) {
            postPageUrl = href;
          }
        }
      }
    }
    return { srcUrl, videoPageUrl, postPageUrl };
  }

  function isValidCandidateRect(v, vw, vh) {
    if (!v || !v.getBoundingClientRect) return null;
    const rect = v.getBoundingClientRect();
    if (rect.width < 120 || rect.height < 90) return null;
    if (rect.bottom <= 0 || rect.right <= 0 || rect.top >= vh || rect.left >= vw) return null;
    if (
      isWeiboHost() &&
      v.tagName !== "VIDEO" &&
      v.tagName !== "BWP-VIDEO" &&
      rect.width > vw * 0.95 &&
      rect.height > vh * 0.92
    ) {
      return null;
    }
    if (isElementHidden(v)) return null;
    return rect;
  }

  function resolvePreferredMediaElement(el, vw, vh) {
    if (!el) return null;
    if (el.tagName !== "VIDEO" && el.querySelector) {
      const innerVideo = el.querySelector("video");
      if (innerVideo && isValidCandidateRect(innerVideo, vw, vh)) {
        return innerVideo;
      }
    }
    return el;
  }

  function findBestVisibleVideo() {
    const vw = window.innerWidth || document.documentElement.clientWidth || 0;
    const vh = window.innerHeight || document.documentElement.clientHeight || 0;

    if (hoveredTarget && document.documentElement && document.documentElement.contains(hoveredTarget)) {
      const preferred = resolvePreferredMediaElement(hoveredTarget, vw, vh);
      if (preferred && isValidCandidateRect(preferred, vw, vh)) {
        return preferred;
      }
    }

    const candidates = [];
    collectCandidateElements(document, 0, candidates);
    let best = null;
    let bestScore = 0;

    for (const v of candidates) {
      const rect = isValidCandidateRect(v, vw, vh);
      if (!rect) continue;
      const visW = Math.min(rect.right, vw) - Math.max(rect.left, 0);
      const visH = Math.min(rect.bottom, vh) - Math.max(rect.top, 0);
      const area = visW * visH;
      const isNativeMedia = v.tagName === "VIDEO" || v.tagName === "BWP-VIDEO";
      const score = area * (isNativeMedia ? 1.25 : 1.0);
      if (score > bestScore) {
        bestScore = score;
        best = v;
      }
    }
    return resolvePreferredMediaElement(best, vw, vh);
  }

  function updateFloatingBar() {
    if (location.href !== lastPageUrl) {
      lastPageUrl = location.href;
      cachedFormatsUrl = null;
      cachedFormats = null;
      hoveredTarget = null;
      closeMenu();
    }
    if (!document.documentElement) return;
    if (document.fullscreenElement || dismissedUrls.has(location.href)) {
      closeMenu();
      if (barEl) barEl.style.display = "none";
      return;
    }
    const video = findBestVisibleVideo();
    if (!video) {
      closeMenu();
      if (barEl) barEl.style.display = "none";
      return;
    }
    const bar = ensureBar();
    const rect = video.getBoundingClientRect();
    const vw = window.innerWidth || document.documentElement.clientWidth || 1280;
    const vh = window.innerHeight || document.documentElement.clientHeight || 720;
    const barWidth = 192;
    const minTop = isWeiboHost() && rect.top < 64 && rect.bottom > 116 ? 64 : 8;
    const top = Math.max(minTop, Math.min(rect.top + 8, vh - 40));
    const left = Math.max(8, Math.min(rect.right - barWidth - 8, vw - barWidth - 8));
    bar.style.top = `${Math.round(top)}px`;
    bar.style.left = `${Math.round(left)}px`;
    bar.style.display = "inline-flex";
    if (menuOpen) {
      positionMenu();
    }
  }

  function handlePointerHover(ev) {
    const t = ev && ev.target;
    if (!t || typeof t.closest !== "function") return;
    if ((barEl && barEl.contains(t)) || (menuEl && menuEl.contains(t))) {
      return;
    }
    const selector = isWeiboHost()
      ? `${CANDIDATE_SELECTORS}, ${WEIBO_CONTAINER_SELECTORS}`
      : CANDIDATE_SELECTORS;
    const hit = t.closest(selector);
    if (!hit) return;
    const vw = window.innerWidth || document.documentElement.clientWidth || 1280;
    const vh = window.innerHeight || document.documentElement.clientHeight || 720;
    const preferred = resolvePreferredMediaElement(hit, vw, vh);
    if (!preferred || !isValidCandidateRect(preferred, vw, vh)) return;
    if (hoveredTarget !== preferred) {
      hoveredTarget = preferred;
      if (!hoverUpdateScheduled) {
        hoverUpdateScheduled = true;
        setTimeout(() => {
          hoverUpdateScheduled = false;
          updateFloatingBar();
        }, 80);
      }
    }
  }

  document.addEventListener("pointermove", handlePointerHover, { passive: true, capture: true });
  document.addEventListener("mouseover", handlePointerHover, { passive: true, capture: true });
  document.addEventListener("play", updateFloatingBar, true);

  document.addEventListener(
    "click",
    (ev) => {
      if (!menuOpen) return;
      if (
        (menuEl && menuEl.contains(ev.target)) ||
        (barEl && barEl.contains(ev.target))
      ) {
        return;
      }
      closeMenu();
    },
    true
  );
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && menuOpen) {
      closeMenu();
    }
  });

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
