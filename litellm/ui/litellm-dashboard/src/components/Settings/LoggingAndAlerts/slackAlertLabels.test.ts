import { expect, it } from "vitest";

import { slackAlertKeys } from "./slackAlertLabels";

it("keeps a selected Slack alert visible when change requests are disabled", () => {
  const keys = slackAlertKeys([
    { name: "email", enable_change_requests: true },
    { name: "slack", active_alerts: ["agent_change_proposed"] },
  ]);

  expect(keys).toContain("agent_change_proposed");
  expect(keys).not.toContain("agent_change_decided");
});

it("keeps a cleared Slack webhook visible without enabling other change alerts", () => {
  const keys = slackAlertKeys([{ name: "slack", alerts_to_webhook: { agent_change_decided: "" } }]);

  expect(keys).toContain("agent_change_decided");
  expect(keys).not.toContain("agent_change_proposed");
});
