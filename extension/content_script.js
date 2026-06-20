const keyIntervals = [];
let lastKeyTime = null;
let mouseDistance = 0;
let lastMouse = null;
const startedAt = performance.now();

window.addEventListener("keydown", () => {
  const now = performance.now();
  if (lastKeyTime !== null) {
    keyIntervals.push(now - lastKeyTime);
  }
  lastKeyTime = now;
});

window.addEventListener("mousemove", (event) => {
  if (lastMouse) {
    mouseDistance += Math.hypot(event.clientX - lastMouse.x, event.clientY - lastMouse.y);
  }
  lastMouse = { x: event.clientX, y: event.clientY };
});

window.addEventListener(
  "submit",
  () => {
    const durationS = Math.max((performance.now() - startedAt) / 1000, 1);
    const meanKeyInterval =
      keyIntervals.length > 0
        ? keyIntervals.reduce((total, value) => total + value, 0) / keyIntervals.length
        : 180;

    chrome.runtime.sendMessage({
      type: "identity_trust_signal",
      payload: {
        user_id: document.querySelector("[name='user_id'], [name='username'], [name='email']")?.value || "web-user-demo",
        channel: "web",
        event_type: "login",
        device_fingerprint: `${navigator.platform}-${screen.width}x${screen.height}-${navigator.language}`,
        ip_address: "client-side-redacted",
        geo: null,
        behavioral: {
          mean_key_interval_ms: meanKeyInterval,
          mouse_velocity_px_s: mouseDistance / durationS,
          session_duration_s: durationS,
          action_count: keyIntervals.length,
        },
        failed_login_count_10m: 0,
      },
    });
  },
  true,
);
