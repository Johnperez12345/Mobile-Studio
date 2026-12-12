# Mobile Studio MCP Relay

Zero-credit-card **Vercel Serverless** MCP Relay and ChatGPT Connect Code bridge for **Mobile Studio**.

It gives every Mobile Studio user:
- A **permanent HTTPS MCP URL** (`https://<your-app>.vercel.app/api/mcp/<key>`) that works with **MCP-compatible clients** that support custom remote Streamable HTTP MCP servers (including Claude, Gemini, Grok, and Mistral where custom connectors are available) even when the underlying phone tunnel URL changes. ChatGPT uses the separate OpenAPI bridge below.
- A **Connect Code bridge** (`/api/gpt/openapi.json` + `/api/gpt/call`) for a **ChatGPT Custom GPT** ("Mobile Studio Companion").

Built with zero runtime npm dependencies—plain TypeScript + native `fetch` talking directly to **Upstash Redis REST** (with an automatic in-memory `Map` fallback for local/quick testing).

---

## 3-Step Zero-Credit-Card Deployment

### Step 1: Push to GitHub
Push your repository containing the `mcp-relay/` folder to GitHub (public or private).

### Step 2: Import `mcp-relay` in Vercel Hobby (Free Tier)
1. Sign in to [Vercel](https://vercel.com) on the **Hobby Free Tier** (no credit card required).
2. Click **Add New → Project** and import your GitHub repository.
3. Under **Root Directory**, click **Edit** and select `mcp-relay`.
4. Leave Framework Preset as **Other** and click **Deploy**.

### Step 3: Add Upstash Redis (Free Tier) & Copy Your URL
1. Open your deployed Vercel project → **Storage** (or **Integrations / Marketplace**) → add **Upstash Redis** (Free Tier, no credit card required).
2. Connect it to your project—Vercel automatically injects:
   - `UPSTASH_REDIS_REST_URL`
   - `UPSTASH_REDIS_REST_TOKEN`
3. Trigger a **Redeploy** so the serverless functions pick up the new environment variables.
4. Copy your deployment URL (`https://<your-app>.vercel.app`) and paste it into:
   - **Mobile Studio → MCP Settings → Relay URL**: `https://<your-app>.vercel.app`
   - **Claude / ChatGPT Connectors**: `https://<your-app>.vercel.app/api/mcp/<your-key>`
   - **ChatGPT Custom GPT → Actions → Import from URL**: `https://<your-app>.vercel.app/api/gpt/openapi.json`

> **Note:** If `UPSTASH_REDIS_REST_URL` / `UPSTASH_REDIS_REST_TOKEN` are not set, the relay falls back to an in-memory `Map` for quick testing. Because serverless instances can cold-start or scale horizontally, add Upstash Redis for reliable production use.

---

## API Endpoints

| Method | Path | Purpose |
| --- | --- | --- |
| `POST` | `/api/register` | Register `{ key, tunnelUrl, token? }` (24h TTL). Returns `permanentMcpUrl`, `gptEndpoint`, and `gptOpenApiUrl`. |
| `DELETE` | `/api/register` | Remove `{ key }` mapping when Mobile Studio shuts down MCP. |
| `POST` / `GET` / `DELETE` | `/api/mcp/<key>` | Permanent Streamable HTTP / SSE MCP proxy (forwards `Mcp-Session-Id`, `Authorization`, and injects `bypass-tunnel-reminder: true`). |
| `GET` | `/api/gpt/openapi.json` | Dynamically generates the OpenAPI 3.1.0 schema pointing to your deployed Vercel host for ChatGPT Custom GPT Actions. |
| `POST` | `/api/gpt/call` | ChatGPT Connect Code bridge supporting `{ connectCode, action: "list_tools" }` and `{ connectCode, action: "call_tool", toolName, arguments }`. |
| `POST` | `/api/gpt/tools` | Alias rewritten to `/api/gpt/call` for the OpenAPI `listTools` operation. |

## Security & Validation
- **Key validation:** `key` / `connectCode` must be 32–128 URL-safe characters (`A-Z`, `a-z`, `0-9`, `_`, `-`).
- **SSRF protection:** `tunnelUrl` must be `https://`, contain no embedded credentials, and cannot target `localhost`, `.local`, `.internal`, or private/link-local/reserved IPv4 & IPv6 ranges.
- **Offline handling:** Unregistered or expired keys return HTTP `503` with a clear message instructing the user to toggle MCP ON in Mobile Studio.

## Gemini MCP (no OAuth setup)

Gemini uses the same secret-keyed permanent Streamable HTTP MCP URL as Claude and Grok. The app appends `?schema=gemini` so Mobile Studio returns Gemini-compatible tool schemas and restores Gemini arguments before dispatch.

Users only paste this URL into Gemini Connected Apps:

- `https://<your-domain>/api/mcp/<your-connect-code>?schema=gemini`

No OAuth login, Client ID, Client Secret, Authorization URL, Token URL, or Additional settings are required. The unguessable Connect Code is embedded in the URL path, so the URL itself is a credential. Treat it like a password and regenerate it in Mobile Studio if it is exposed.

## Local Typecheck

```bash
cd mcp-relay
npm install
npm run typecheck
```
