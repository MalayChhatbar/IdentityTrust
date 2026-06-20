const rows = document.querySelector("#eventRows");
const detailPanel = document.querySelector("#detailPanel");
const socketState = document.querySelector("#socketState");
const totals = {
  total: document.querySelector("#totalEvents"),
  stepUps: document.querySelector("#stepUps"),
  blocks: document.querySelector("#blocks"),
  socAlerts: document.querySelector("#socAlerts"),
};

const state = {
  events: [],
  normalCount: 0,
};

function title(value) {
  return String(value).replaceAll("_", " ");
}

function scoreClass(score) {
  if (score >= 70) return "high";
  if (score >= 30) return "medium";
  return "low";
}

function updateMetrics() {
  totals.total.textContent = state.events.length;
  totals.stepUps.textContent = state.events.filter((item) => item.assessment.decision === "soft_challenge").length;
  totals.blocks.textContent = state.events.filter((item) => item.assessment.decision === "hard_block").length;
  totals.socAlerts.textContent = state.events.filter((item) => item.assessment.decision === "soc_alert").length;
}

function renderRows() {
  rows.innerHTML = "";
  state.events.slice(-80).reverse().forEach((item, index) => {
    const assessment = item.assessment;
    const activeFactors = assessment.contributing_factors.filter((factor) => factor.triggered);
    const tr = document.createElement("tr");
    tr.innerHTML = `
      <td class="mono">${assessment.user_id}</td>
      <td>${title(assessment.channel)}</td>
      <td>${title(assessment.event_type)}</td>
      <td><span class="score ${scoreClass(assessment.score)}">${assessment.score.toFixed(0)}</span></td>
      <td class="decision">${title(assessment.decision)}</td>
      <td><div class="reasons">${
        activeFactors.length
          ? activeFactors.map((factor) => `<span class="reason">${factor.name}</span>`).join("")
          : '<span class="reason">baseline match</span>'
      }</div></td>
    `;
    tr.addEventListener("click", () => renderDetail(item));
    rows.appendChild(tr);
    if (index === 0) renderDetail(item);
  });
}

function renderDetail(item) {
  const assessment = item.assessment;
  detailPanel.className = "";
  detailPanel.innerHTML = `
    <p><strong class="mono">${assessment.user_id}</strong></p>
    <p>Decision: <strong>${title(assessment.decision)}</strong> with score <strong>${assessment.score.toFixed(1)}</strong></p>
    <div>
      ${assessment.contributing_factors
        .map(
          (factor) => `
          <div class="factor">
            <strong>${factor.triggered ? "Triggered" : "Clear"}: ${factor.name}</strong>
            <p>${factor.description} Weight ${factor.weight}${factor.critical ? ", critical SOC route" : ""}.</p>
          </div>
        `,
        )
        .join("")}
    </div>
  `;
}

function ingestDashboardEvent(item) {
  state.events.push(item);
  updateMetrics();
  renderRows();
}

function connectSocket() {
  const protocol = location.protocol === "https:" ? "wss" : "ws";
  const socket = new WebSocket(`${protocol}://${location.host}/ws/dashboard`);
  socket.addEventListener("open", () => {
    socketState.textContent = "Live";
  });
  socket.addEventListener("close", () => {
    socketState.textContent = "Reconnecting";
    setTimeout(connectSocket, 900);
  });
  socket.addEventListener("message", (message) => {
    ingestDashboardEvent(JSON.parse(message.data));
  });
}

function baseEvent(overrides = {}) {
  return {
    user_id: "cust-1042",
    channel: "web",
    event_type: "login",
    device_fingerprint: "trusted-thinkpad",
    ip_address: "203.0.113.14",
    geo: { lat: 23.2156, lon: 72.6369 },
    behavioral: {
      mean_key_interval_ms: 142,
      mouse_velocity_px_s: 560,
      session_duration_s: 42,
      action_count: 13,
    },
    failed_login_count_10m: 0,
    ...overrides,
  };
}

async function postEvent(event) {
  const response = await fetch("/v1/events", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(event),
  });
  if (!response.ok) throw new Error(`ingest failed: ${response.status}`);
}

document.querySelector("#normalBtn").addEventListener("click", async () => {
  state.normalCount += 1;
  await postEvent(
    baseEvent({
      channel: state.normalCount % 2 === 0 ? "mobile" : "web",
      device_fingerprint: "trusted-thinkpad",
    }),
  );
});

document.querySelector("#riskBtn").addEventListener("click", async () => {
  await postEvent(
    baseEvent({
      user_id: "admin-77",
      channel: "internal",
      event_type: "privileged_action",
      device_fingerprint: "unknown-vdi-session",
      ip_address: "198.51.100.72",
      geo: { lat: 51.5072, lon: -0.1276 },
      behavioral: {
        mean_key_interval_ms: 52,
        mouse_velocity_px_s: 1600,
        session_duration_s: 9,
        action_count: 76,
      },
      failed_login_count_10m: 5,
      role: "database_admin",
    }),
  );
});

connectSocket();
