import type { VercelRequest, VercelResponse } from "@vercel/node";
import { baseUrl, clientId } from "../../lib/oauth";
export default function handler(req: VercelRequest, res: VercelResponse): void {
  res.setHeader("Access-Control-Allow-Origin", "*");
  res.setHeader("Cache-Control", "public, max-age=300");
  const issuer = baseUrl(req);
  res.status(200).json({
    issuer,
    authorization_endpoint: `${issuer}/api/oauth/authorize`,
    token_endpoint: `${issuer}/api/oauth/token`,
    response_types_supported: ["code"],
    grant_types_supported: ["authorization_code", "refresh_token"],
    token_endpoint_auth_methods_supported: ["client_secret_basic", "client_secret_post"],
    code_challenge_methods_supported: ["S256"],
    scopes_supported: ["mcp:tools"],
    ...(clientId() ? { client_id: clientId() } : {})
  });
}
