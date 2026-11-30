// Same-origin page fetch for personal Teams (`teams.live.com`). The acquire() gate
// above still needs a Graph bootstrap token; chatsvc/CSA calls use cookies only.
try {
  const headers = { ...(args.headers || {}) };
  const init = {
    method: args.method,
    credentials: "include",
    headers,
  };
  if (args.body !== null && args.body !== undefined) {
    init.body = typeof args.body === "string" ? args.body : JSON.stringify(args.body);
  }
  const response = await fetch(args.url, init);
  const text = await response.text();
  let body = text;
  try {
    body = text ? JSON.parse(text) : null;
  } catch (error) {}
  return {
    status: response.status,
    retryAfter: response.headers.get("Retry-After"),
    body,
  };
} catch (error) {
  return { status: 0, body: String(error) };
}
