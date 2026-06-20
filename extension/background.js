chrome.runtime.onMessage.addListener((message) => {
  if (message.type !== "identity_trust_signal") return;

  fetch("http://127.0.0.1:8080/v1/events", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(message.payload),
  }).catch(() => {
    // Demo collector intentionally avoids interrupting the banking page.
  });
});
