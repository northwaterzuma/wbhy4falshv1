document.addEventListener("DOMContentLoaded", async () => {
  const statusEl = document.getElementById("bridge-status");
  const installEl = document.getElementById("install-cmd");
  const listEl = document.getElementById("candidate-list");
  const toggleEl = document.getElementById("toggle-intercept");
  const msgEl = document.getElementById("action-msg");
  const pageBtn = document.getElementById("btn-download-page");
  const refreshBtn = document.getElementById("btn-refresh");

  let activeTab = null;
  try {
    const tabs = await chrome.tabs.query({ active: true, currentWindow: true });
    activeTab = tabs[0] || null;
  } catch (_) {}

  async function refreshState() {
    chrome.runtime.sendMessage(
      { type: "get_tab_state", tabId: activeTab ? activeTab.id : null },
      (state) => {
        if (!state) return;
        toggleEl.checked = Boolean(state.autoInterceptEnabled);
        if (state.connected) {
          statusEl.textContent = "Native Host 已连接 (com.rustcatch.bridge)";
          statusEl.className = "status-ok";
          installEl.style.display = "none";
        } else {
          statusEl.textContent = `未连接: ${state.lastError || "请注册宿主并启动 RustCatch"}`;
          statusEl.className = "status-err";
          installEl.style.display = "block";
          installEl.textContent = `rustcatch-cli register-host --extension-id ${state.extensionId} --install`;
        }

        const cands = state.candidates || [];
        if (cands.length === 0) {
          listEl.textContent = "当前标签页暂无嗅探到的流媒体资源";
          return;
        }
        listEl.innerHTML = "";
        for (const item of cands) {
          const row = document.createElement("div");
          row.className = "cand-item";
          const left = document.createElement("div");
          left.className = "cand-name";
          left.title = item.url;
          const badge = document.createElement("span");
          badge.className = "badge";
          badge.textContent = String(item.kind || "media").toUpperCase();
          left.appendChild(badge);
          const sizeBytes = Number(item.contentLength || 0);
          const sizeSuffix =
            sizeBytes >= 1024 * 1024
              ? ` (${(sizeBytes / (1024 * 1024)).toFixed(1)} MB)`
              : sizeBytes >= 1024
              ? ` (${Math.round(sizeBytes / 1024)} KB)`
              : "";
          left.appendChild(document.createTextNode(`${String(item.filename || item.url)}${sizeSuffix}`));
          const btn = document.createElement("button");
          btn.className = "btn";
          btn.textContent = "下载";
          btn.addEventListener("click", () => {
            msgEl.textContent = "正在发送到 RustCatch...";
            chrome.runtime.sendMessage(
              {
                type: "send_candidate",
                url: item.url,
                filename: item.filename,
                kind: item.kind,
                pageUrl: activeTab ? activeTab.url : item.url,
                referer: item.referer || (activeTab ? activeTab.url : null)
              },
              (res) => {
                msgEl.textContent = res && res.ok ? "已加入 RustCatch 下载队列" : `发送失败: ${(res && res.error) || "未知错误"}`;
              }
            );
          });
          row.appendChild(left);
          row.appendChild(btn);
          listEl.appendChild(row);
        }
      }
    );
  }

  toggleEl.addEventListener("change", () => {
    chrome.runtime.sendMessage({ type: "toggle_intercept", enabled: toggleEl.checked });
  });

  pageBtn.addEventListener("click", () => {
    if (!activeTab || !activeTab.url) return;
    msgEl.textContent = "正在发送当前页面地址到 RustCatch...";
    chrome.runtime.sendMessage({ type: "send_page_url", pageUrl: activeTab.url }, (res) => {
      msgEl.textContent = res && res.ok ? "已发送页面至 RustCatch 媒体引擎" : `发送失败: ${(res && res.error) || "未知错误"}`;
    });
  });

  refreshBtn.addEventListener("click", refreshState);
  refreshState();
});
