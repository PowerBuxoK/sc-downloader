browser.runtime.onMessage.addListener((msg) => {
  fetch("http://127.0.0.1:61112/dl_by_url?url=" + encodeURIComponent(msg.url));
});
