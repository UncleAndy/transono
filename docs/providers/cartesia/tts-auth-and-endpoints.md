const ws = new WebSocket("wss://api.cartesia.ai/tts/websocket", {
  headers: {
    // "X-Api-Key": CARTESIA_API_KEY,
    // OR
    // "Authorization": `Bearer ${CARTESIA_API_KEY}`,
  },
});
```

The header-based WebSocket example above is for server-side clients that support custom headers. In browsers, use an access token and query parameters instead.

## Browser apps: use access tokens

Never ship a Cartesia API key in browser code. A user can extract it and make requests on your account.

Instead, generate a short-lived access token on your server and return that token to the browser.

## Prerequisites

Before implementing Access Tokens:

1. Configure your server with a Cartesia API key
2. Implement user authentication in your application
3. Establish secure client-server communication

### Available Grants

Access Tokens support granular permissions through grants. Both TTS and STT grants are optional:

**TTS Grant**: With `grants: { tts: true }`, clients have access to:

* `/tts/bytes` - Synchronous TTS generation streamed with chunked encoding
* `/tts/sse` - Server-sent events for streaming
* `/tts/websocket` - WebSocket-based streaming

**STT Grant**: With `grants: { stt: true }`, clients have access to:

* `/stt/websocket` - WebSocket-based speech-to-text streaming
* `/stt` - Batch speech-to-text processing
* `/audio/transcriptions` - OpenAI-compatible transcription endpoint

**Agents Grant**: With `grants: { agent: true }`, clients have access to:

* the Agents WebSocket calling endpoint

You can request one or more grants in a single token:

```json theme={null}
grants: { tts: true, stt: true, agent: false }
```

## Implementation Guide

### 1. Token Generation (Server-side)

Make a request to generate a new access token using cURL or the official client libraries:

```bash cURL lines theme={null}
# TTS and STT access
curl --location 'https://api.cartesia.ai/access-token' \
  -H 'Cartesia-Version: 2026-08-14' \
  -H 'Content-Type: application/json' \
  -H 'Authorization: Bearer sk_car_...' \
  -d '{ "grants": {"tts": true, "stt": true}, "expires_in": 60}'
```

```javascript JavaScript lines theme={null}
import Cartesia from "@cartesia/cartesia-js";

const client = new Cartesia({ apiKey: "YOUR_API_KEY" });

// TTS and STT access
await client.accessToken.create({
  grants: {
    tts: true,
    stt: true
  },
  expires_in: 60
});
```

```python Python lines theme={null}
from cartesia import Cartesia

client = Cartesia(
  api_key="YOUR_API_KEY"
)

# TTS and STT access
response = client.access_token.create(
  grants={"tts": True, "stt": True}, # Grant both permissions
  expires_in=60 # Token expires in 60 seconds
)

# The response will contain the access token
print(f"Access Token: {response.token}")
```

```typescript JavaScript (fetch) lines theme={null}
// TTS and STT access
const response = await fetch("https://api.cartesia.ai/access-token", {
  method: "POST",
  headers: {
    "Content-Type": "application/json",
    "Cartesia-Version": "2026-08-14",
    Authorization: "Bearer <your_api_key>",
  },
  body: JSON.stringify({
    grants: { tts: true, stt: true },
    expires_in: 60, // 1 minute
  }),
});

const { token } = await response.json();
```

For detailed API specifications, see the [Token API Reference](/api-reference/auth/access-token).

### 2. Token Storage (Client-side)

Store the token securely, such as setting an HTTP-only cookie with a matching token expiration. The cookie should be `httpOnly`, `secure`, and `sameSite: "strict"`.

### 3. Making Authenticated Requests Using the API

```typescript lines theme={null}
// Using TTS with access token
const ttsResponse = await fetch("https://api.cartesia.ai/tts/bytes", {
