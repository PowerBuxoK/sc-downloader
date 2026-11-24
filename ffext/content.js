const dl_btn = document.createElement("button");
dl_btn.textContent = "download";
dl_btn.style.cssText =
  "position:fixed;right:20px;bottom:20px;z-index:99999;";
document.body.appendChild(dl_btn);

dl_btn.addEventListener("click", () => {
  browser.runtime.sendMessage({ url: location.origin + location.pathname });
});
