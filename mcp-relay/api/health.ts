import type { VercelRequest, VercelResponse } from "@vercel/node";
import { isUsingUpstash, setCorsHeaders } from "../lib/store";

export default function handler(req: VercelRequest, res: VercelResponse): void {
  setCorsHeaders(res);
  if (req.method === "OPTIONS") {
    res.status(204).end();
    return;
  }
  if (req.method !== "GET") {
    res.status(405).json({ ok: false, error: "Method not allowed. Use GET." });
    return;
  }

  const persistentStorage = isUsingUpstash();
  res.status(200).json({
    ok: true,
    service: "rustudio-mcp-relay",
    status: "online",
    storage: persistentStorage ? "upstash" : "memory-fallback",
    persistentStorageConfigured: persistentStorage,
    timestamp: new Date().toISOString(),
  });
}
