> ## AI Agent Context
> - Full documentation index: https://aistudio.google.com/llms.txt
> - Gemini Docs MCP server (consistent live info): https://gemini-api-docs-mcp.dev
> - Coding agent skills & setup guide: https://aistudio.google.com/docs/coding-agents.md
> - Step-by-step agent setup instructions: https://aistudio.google.com/docs/agent-setup-prompt.md

# Live Interactions API

The Live Interactions API extends the [Interactions API](/docs/interactions-overview) with low-latency, bidirectional audio and video streaming over WebRTC and WebSockets. Use it to build browser, mobile, and server-side voice and multimodal apps with [Gemini Live 1](/docs/models/gemini-live-1) (`gemini-live-1`) and [Gemini Live Duplex 1](/docs/models/gemini-live-duplex-1) (`gemini-live-duplex-1`).

*   WebRTC for browsers and mobile clients: Negotiate native RTP audio and video tracks through `/v1beta/interactions/{id}:webrtc` while exchanging JSON events over an `"events"` DataChannel.
*   WebSockets for server backends: Stream base64 16 kHz PCM audio, 1 FPS JPEG video, and JSON events over `wss://generativelanguage.googleapis.com/v1beta/interactions/live`.
*   Interaction-scoped ephemeral tokens: Mint short-lived `auth_tokens/...` credentials on your backend so your long-lived API key stays off client devices.
*   Unified tool and lifecycle events: Handle asynchronous `function_call` invocations, Google Search grounding, live transcripts, and server-initiated reconnection notices on one protocol.

[Try Gemini Live 1 in AI Studio](https://aistudio.google.com/live?model=gemini-live-1) [Try Duplex 1 in AI Studio](https://aistudio.google.com/live?model=gemini-live-duplex-1) [Clone examples from GitHub](https://github.com/google-gemini/gemini-live-api-examples)

> **Note:**
> 
> Both `gemini-live-1` (Stable / GA) and `gemini-live-duplex-1` (released on `v1beta`) are available on both Free and Paid tiers. The Live Interactions API endpoints and SDK helpers (`google-genai >= 3.11.0`, `@google/genai >= 3.11.0` for the public typed Live Interactions schemas and exports) are on `v1beta` and may change. Sessions require `"store": false`; see [Limitations](/docs/live-api/live-interactions#limitations) for details.

## Supported models {#supported-models}

Both models use the same Live Interactions endpoints and session lifecycle, but their conversational mechanics differ.

<table>
<thead>
<tr>
<th>

Capability

</th>
<th>

Gemini Live 1 (`gemini-live-1`)

</th>
<th>

Gemini Live Duplex 1 (`gemini-live-duplex-1`)

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Release status

</th>
<th>

Stable (GA); Free and Paid tiers

</th>
<th>

Released on `v1beta`; Free and Paid tiers; not for always-on applications

</th>
</tr>
<tr>
<td>

Conversational paradigm

</td>
<td>

Turn-based dialogue with barge-in

</td>
<td>

Full-duplex overlapping audio-visual stream

</td>
</tr>
<tr>
<td>

Supported transports

</td>
<td>

Live Interactions (WebRTC, WebSocket) and `BidiGenerateContent` (WebSocket)

</td>
<td>

Live Interactions (WebRTC, WebSocket) only

</td>
</tr>
<tr>
<td>

Input modalities

</td>
<td>

16 kHz PCM audio, 1 FPS JPEG video, discrete text turns (`input`), create-time silent history seeding (`input` + `input_mode: "silent"`)

</td>
<td>

16 kHz PCM audio and 1 FPS JPEG video, plus create-time silent history seeding (`input` + `input_mode: "silent"`; no mid-session discrete text turns)

</td>
</tr>
<tr>
<td>

Turn completion and interruption signals

</td>
<td>

Emits `output.audio.stop`, `interaction.status_update` (`idle`), and `output.interrupted`

</td>
<td>

Continuous 24 kHz audio stream without `output.interrupted`

</td>
</tr>
<tr>
<td>

Manual VAD (`vad_mode: "manual"`)

</td>
<td>

Supported on WebSocket only (rejected on WebRTC)

</td>
<td>

Not supported (full-duplex auto turn-taking only)

</td>
</tr>
<tr>
<td>

Mid-session `interaction.update`

</td>
<td>

Supported on API-key sessions (rejected on `auth_tokens/...` sessions)

</td>
<td>

Custom-function `tools`-only updates on API-key sessions (`system_instruction` and `google_search` updates are rejected)

</td>
</tr>
<tr>
<td>

`generation_config.thinking_level`

</td>
<td>

`"minimal"` (default when omitted), `"low"`, `"medium"`, `"high"`

</td>
<td>

`"low"`, `"medium"` (default), `"high"` (`"minimal"` is rejected)

</td>
</tr>
</tbody>
</table>

For guidance on choosing between models, see [Choosing a Live model](/docs/live-api#choose-a-model). To learn about full-duplex design patterns, rolling captions, and current limitations, read the [Full-duplex guide](/docs/live-api/duplex).

## Choose a transport {#transport}

Pick the transport that fits where your client runs.

<table>
<thead>
<tr>
<th>

Dimension

</th>
<th>

WebRTC (`:webrtc` + DataChannel)

</th>
<th>

WebSocket (`/v1beta/interactions/live`)

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Recommended for

</th>
<th>

Browser and mobile apps, interactive audio-visual UIs, and all `gemini-live-duplex-1` client apps

</th>
<th>

Server-to-server backends, Node.js and Python services, replay harnesses, and manual VAD workflows

</th>
</tr>
<tr>
<td>

Audio path

</td>
<td>

Native RTP Opus tracks (`MediaStream`) with built-in jitter buffering, echo handling, and continuous silence framing

</td>
<td>

Base64 16 kHz 16-bit mono PCM in (`input.audio.append`), base64 24 kHz PCM out (`output.audio.append`)

</td>
</tr>
<tr>
<td>

Video path

</td>
<td>

Native WebRTC video track or 1 FPS JPEG frames over the `"events"` DataChannel

</td>
<td>

1 FPS base64 JPEG frames (`input.video.append`)

</td>
</tr>
<tr>
<td>

VAD modes

</td>
<td>

Automatic VAD only (`vad_mode: "manual"` returns HTTP `400`)

</td>
<td>

Automatic VAD (default) and Manual VAD (`gemini-live-1` only)

</td>
</tr>
<tr>
<td>

Authentication

</td>
<td>

Interaction-scoped `auth_tokens/...` minted by your backend (recommended) or API key

</td>
<td>

`x-goog-api-key` header (server) or `?auth_token=...` query parameter (browser)

</td>
</tr>
</tbody>
</table>

Install the latest Google GenAI SDK for your runtime:

Python

```bash
pip install -U google-genai
```

JavaScript

```bash
npm install @google/genai
```

## Quickstart: Connect over WebRTC {#webrtc}

Every WebRTC session follows three steps on `v1beta`:

1.  Your backend creates the interaction (`POST /v1beta/interactions`) with `"store": false` and mints an interaction-scoped `auth_token`.
2.  Your client sends an SDP offer to `POST /v1beta/interactions/{id}:webrtc` using the `auth_token` and applies the returned SDP answer.
3.  Audio and video flow over RTP tracks while transcripts, tool calls, and status events flow over the `"events"` `RTCDataChannel`.

First, create the live interaction and mint an interaction-scoped `auth_token` on your backend. Swap `model` between `"gemini-live-1"` and `"gemini-live-duplex-1"` as needed:

Python

```python
from google import genai

server_client = genai.Client(http_options={"api_version": "v1beta"})


def create_live_session() -> dict[str, str]:
  interaction = server_client.interactions.create(
      model="gemini-live-1",  # Or "gemini-live-duplex-1"
      store=False,
      system_instruction="You are a helpful, concise voice assistant.",
      generation_config={
          "thinking_level": "low",
          "speech_config": [{"voice": "Fola", "language": "en-US"}],
      },
      api_version="v1beta",
  )

  token = server_client.interactions.auth_tokens.create(
      interaction.id,
      api_version="v1beta",
  )

  # Return only { interactionId, authToken } to the browser.
  return {"interactionId": interaction.id, "authToken": token.auth_token}
```

JavaScript

```javascript
import { GoogleGenAI } from "@google/genai";

const serverAi = new GoogleGenAI({
  apiKey: process.env.GEMINI_API_KEY,
  apiVersion: "v1beta",
});

export async function createLiveSession() {
  const interaction = await serverAi.interactions.create({
    model: "gemini-live-1", // Or "gemini-live-duplex-1"
    store: false,
    system_instruction: "You are a helpful, concise voice assistant.",
    generation_config: {
      thinking_level: "low",
      speech_config: [{ voice: "Fola", language: "en-US" }],
    },
    api_version: "v1beta",
  });

  const { auth_token } = await serverAi.interactions.authTokens.create(
    interaction.id,
    { api_version: "v1beta" },
  );

  // Return only { interactionId, authToken } to the browser.
  return { interactionId: interaction.id, authToken: auth_token };
}
```

REST

```bash
# 1. Create the live interaction on your backend (set store: false; omit input, or pass input with input_mode: "silent" to seed context).
INTERACTION_ID=$(curl -sS -X POST \
  "https://generativelanguage.googleapis.com/v1beta/interactions" \
  -H "x-goog-api-key: $GEMINI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "model": "gemini-live-1",
    "store": false,
    "system_instruction": "You are a helpful, concise voice assistant.",
    "generation_config": {
      "thinking_level": "low",
      "speech_config": [
        { "voice": "Fola", "language": "en-US" }
      ]
    }
  }' | jq -r '.id')

# 2. Mint an interaction-scoped ephemeral token.
AUTH_TOKEN=$(curl -sS -X POST \
  "https://generativelanguage.googleapis.com/v1beta/interactions/${INTERACTION_ID}/auth_tokens" \
  -H "x-goog-api-key: $GEMINI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{}' | jq -r '.auth_token')
```

Next, connect from the browser. The `@google/genai` SDK handles SDP negotiation, track binding, and DataChannel framing through `InteractionWebRTCTransport`:

JavaScript

```javascript
import { GoogleGenAI, InteractionWebRTCTransport } from "@google/genai";

export async function connectLiveWebRtc(interactionId, authToken, audioElement) {
  const mediaStream = await navigator.mediaDevices.getUserMedia({
    audio: {
      echoCancellation: true,
      noiseSuppression: true,
      autoGainControl: true,
    },
  });

  const clientAi = new GoogleGenAI({ apiKey: authToken, apiVersion: "v1beta" });
  const session = await clientAi.interactions.connect(
    interactionId,
    {
      transport: new InteractionWebRTCTransport({ mediaStream, audioElement }),
      api_version: "v1beta",
    },
    { timeout_ms: 30_000 },
  );

  // Read JSON server events from the "events" DataChannel.
  const transcripts = new Map();
  (async () => {
    try {
      for await (const event of session.receive()) {
        if (event.event_type === "output.transcript.start") {
          transcripts.set(event.transcript_id, {
            source: event.source ?? "model",
            parts: [],
          });
        } else if (
          event.event_type === "output.transcript.delta" &&
          event.transcription_type !== "interim" &&
          event.text
        ) {
          transcripts.get(event.transcript_id)?.parts.push(event.text);
        } else if (event.event_type === "output.transcript.stop") {
          const entry = transcripts.get(event.transcript_id);
          if (entry) {
            console.log(`[${entry.source}] ${entry.parts.join("")}`);
            transcripts.delete(event.transcript_id);
          }
        } else if (event.event_type === "interaction.status_update") {
          console.log("Status:", event.status);
        } else if (event.event_type === "error") {
          console.error("Server error:", event.error);
        }
      }
    } catch (err) {
      console.error("WebRTC receive loop ended with error:", err);
    }
  })();

  return {
    session,
    // Soft-mute the microphone without renegotiating WebRTC.
    setMuted: (muted) => session.transport.setAudioEnabled(!muted),
    // Send a discrete text turn (supported on gemini-live-1 only).
    sendText: (text) => session.send(text),
    // End the session cleanly and release the microphone.
    stop: async () => {
      try {
        await session.complete();
      } finally {
        for (const track of mediaStream.getTracks()) track.stop();
      }
    },
  };
}
```

REST

```bash
# Exchange your local SDP offer (with an "events" DataChannel) for an answer.
curl -sS -X POST \
  "https://generativelanguage.googleapis.com/v1beta/interactions/${INTERACTION_ID}:webrtc?auth_token=${AUTH_TOKEN}" \
  -H "Content-Type: application/json" \
  -d '{"offer_sdp": "<LOCAL_SDP_OFFER>"}'
```

> **Note:**
> 
> WebRTC DataChannel rules: Audio travels over RTP media tracks, not the DataChannel. The server rejects `input.audio.append`, `input.audio.activity_start`, `input.audio.activity_end`, and `input.audio.stop` on the DataChannel. Use `session.transport.setAudioEnabled(false)` (or `micTrack.enabled = false`) to mute audio instead. Send `input` (`gemini-live-1` only), `input.video.append`, `function_result`, `interaction.update` (`gemini-live-1` API-key sessions only; rejected on `auth_tokens/...` sessions), `interaction.complete`, `interaction.cancel`, and `interaction.disconnect` over the DataChannel.

## Quickstart: Connect over WebSocket {#websocket}

Use WebSocket connections from Python or Node.js servers when you stream raw 16 kHz 16-bit signed little-endian mono PCM audio, build replay pipelines, or need manual VAD on `gemini-live-1`.

Audio stream setup happens in `generation_config.audio_config.input_stream` when you create the interaction (defaults to `"audio/pcm;rate=16000"` when omitted). Once connected, stream base64 PCM chunks with `input.audio.append`.

Python

```python
import asyncio
import base64
import contextlib
import wave
from google import genai

CHUNK_BYTES = 3200  # 100 ms of 16 kHz, 16-bit mono PCM


async def main() -> None:
  client = genai.Client(http_options={"api_version": "v1beta"})

  # Load a 16 kHz, 16-bit mono PCM clip and append 2 s of silence for auto VAD.
  with open("input_16k.pcm", "rb") as f:
    pcm_bytes = f.read() + bytes(16000 * 2 * 2)

  interaction = await client.aio.interactions.create(
      model="gemini-live-1",
      store=False,
      system_instruction="You are a helpful, concise voice assistant.",
      generation_config={
          "thinking_level": "low",
          "speech_config": [{"voice": "Fola", "language": "en-US"}],
          "audio_config": {
              "input_stream": "audio/pcm;rate=16000",
              "vad_mode": "auto",
          },
      },
      api_version="v1beta",
  )

  output_pcm = bytearray()

  async with client.aio.interactions.connect(
      interaction.id, api_version="v1beta"
  ) as session:
    stop_sending = asyncio.Event()

    async def send_audio() -> None:
      # Stream 100 ms PCM audio chunks at real-time pace.
      for offset in range(0, len(pcm_bytes), CHUNK_BYTES):
        if stop_sending.is_set():
          break
        chunk = pcm_bytes[offset : offset + CHUNK_BYTES]
        await session.send(
            {
                "event_type": "input.audio.append",
                "data": base64.b64encode(chunk).decode("ascii"),
            }
        )
        await asyncio.sleep(0.1)

    async def recv_events() -> None:
      transcripts: dict[str, tuple[str, list[str]]] = {}
      received_audio = False
      complete_sent = False

      try:
        async for event in session.receive():
          etype = event.event_type
          if etype == "output.audio.append" and event.data:
            received_audio = True
            output_pcm.extend(base64.b64decode(event.data))
          elif etype == "output.transcript.start":
            transcripts[event.transcript_id] = (
                getattr(event, "source", "model") or "model",
                [],
            )
          elif (
              etype == "output.transcript.delta"
              and getattr(event, "transcription_type", None) != "interim"
              and getattr(event, "text", None)
          ):
            if event.transcript_id in transcripts:
              transcripts[event.transcript_id][1].append(event.text)
          elif etype == "output.transcript.stop":
            entry = transcripts.pop(event.transcript_id, None)
            if entry:
              print(f"[{entry[0]}] {''.join(entry[1])}")
          elif (
              etype == "interaction.status_update"
              and event.status == "idle"
              and received_audio
              and not complete_sent
          ):
            # Wait for idle (not the first output.audio.stop) when thinking is on.
            stop_sending.set()
            complete_sent = True
            await session.complete()
          elif etype == "interaction.completed":
            break
          elif etype == "error":
            print("Server error:", event)
            break
      finally:
        stop_sending.set()

    sender = asyncio.create_task(send_audio())
    receiver = asyncio.create_task(recv_events())
    try:
      done, _ = await asyncio.wait(
          {sender, receiver}, return_when=asyncio.FIRST_COMPLETED
      )
      for task in done:
        task.result()
      if not receiver.done():
        await receiver
    finally:
      stop_sending.set()
      for task in (sender, receiver):
        if not task.done():
          task.cancel()
          with contextlib.suppress(asyncio.CancelledError):
            await task

  with wave.open("output_24k.wav", "wb") as wav:
    wav.setnchannels(1)
    wav.setsampwidth(2)
    wav.setframerate(24000)
    wav.writeframes(bytes(output_pcm))


asyncio.run(main())
```

JavaScript

```javascript
import { readFileSync, writeFileSync } from "node:fs";
import { GoogleGenAI } from "@google/genai";

const CHUNK_BYTES = 3200; // 100 ms of 16 kHz, 16-bit mono PCM

async function main() {
  const ai = new GoogleGenAI({ apiVersion: "v1beta" });

  // Load a 16 kHz, 16-bit mono PCM clip and append 2 s of silence for auto VAD.
  const pcmBytes = Buffer.concat([
    readFileSync("input_16k.pcm"),
    Buffer.alloc(16000 * 2 * 2),
  ]);

  const interaction = await ai.interactions.create({
    model: "gemini-live-1",
    store: false,
    system_instruction: "You are a helpful, concise voice assistant.",
    generation_config: {
      thinking_level: "low",
      speech_config: [{ voice: "Fola", language: "en-US" }],
      audio_config: {
        input_stream: "audio/pcm;rate=16000",
        vad_mode: "auto",
      },
    },
    api_version: "v1beta",
  });

  const session = await ai.interactions.connect(interaction.id, {
    transport: "websocket",
    api_version: "v1beta",
  });

  const outputChunks = [];
  const transcripts = new Map();
  let receivedAudio = false;
  let completeSent = false;
  let stopSending = false;

  const receiveLoop = (async () => {
    try {
      for await (const event of session.receive()) {
        if (event.event_type === "output.audio.append" && event.data) {
          receivedAudio = true;
          outputChunks.push(Buffer.from(event.data, "base64"));
        } else if (event.event_type === "output.transcript.start") {
          transcripts.set(event.transcript_id, {
            source: event.source ?? "model",
            parts: [],
          });
        } else if (
          event.event_type === "output.transcript.delta" &&
          event.transcription_type !== "interim" &&
          event.text
        ) {
          transcripts.get(event.transcript_id)?.parts.push(event.text);
        } else if (event.event_type === "output.transcript.stop") {
          const entry = transcripts.get(event.transcript_id);
          if (entry) {
            console.log(`[${entry.source}] ${entry.parts.join("")}`);
            transcripts.delete(event.transcript_id);
          }
        } else if (
          event.event_type === "interaction.status_update" &&
          event.status === "idle" &&
          receivedAudio &&
          !completeSent
        ) {
          // Wait for idle (not the first output.audio.stop) when thinking is on.
          stopSending = true;
          completeSent = true;
          await session.complete();
        } else if (event.event_type === "interaction.completed") {
          break;
        } else if (event.event_type === "error") {
          console.error("Server error:", event.error);
          break;
        }
      }
    } finally {
      stopSending = true;
    }
  })();

  const sendLoop = (async () => {
    for (let offset = 0; offset < pcmBytes.length; offset += CHUNK_BYTES) {
      if (stopSending) break;
      const chunk = pcmBytes.subarray(offset, offset + CHUNK_BYTES);
      await session.send({
        event_type: "input.audio.append",
        data: chunk.toString("base64"),
      });
      await new Promise((resolve) => setTimeout(resolve, 100));
    }
  })();

  await Promise.all([sendLoop, receiveLoop]);
  writeFileSync("output_24k.pcm", Buffer.concat(outputChunks));
}

await main();
```

Exiting Python's `async with` block or calling `session.detach()` sends `interaction.disconnect` and closes the local transport without ending the server-side interaction (on `gemini-live-1`, detached in-memory state stays resident for up to 1 hour; on `gemini-live-duplex-1`, idle or detached sessions terminate after the 60-second `session_idle_timeout`). Call `await session.complete()` and drain until `interaction.completed` to finish cleanly, or call `await session.cancel()` to abort immediately.

When connecting `gemini-live-duplex-1` over WebSocket, you must stream continuous zero-PCM silence chunks even during pauses and tool calls, and keep playback buffers shallow because `output.interrupted` is not emitted. See [Direct WebSocket requirements for Duplex 1](/docs/live-api/duplex#websocket-keepalive).

## Ephemeral authentication tokens {#auth-tokens}

Never embed your long-lived `GEMINI_API_KEY` in browser or mobile code. Instead, mint an interaction-scoped ephemeral token on your backend with `POST /v1beta/interactions/{id}/auth_tokens` and pass that token (`auth_tokens/<64-hex>`) to the client.

*   Reusable within one interaction: A token can be used for the initial connection and for reconnects to the same `interaction.id` until it expires or is revoked.
*   Lifetime: Default TTL is 30 minutes, with a maximum of 20 hours (`expire_time`). Set the shortest `expire_time` that covers your session. The token gates connection and reconnection handshakes; an already connected session continues running until disconnected or completed.
*   Browser WebSocket transport: Browsers cannot attach custom headers to a `WebSocket` upgrade. When you initialize `@google/genai` in the browser with `apiKey: authToken`, the SDK passes `?auth_token=...` on the WebSocket URL automatically.
*   Restricted operations: `interaction.update` is rejected (`PERMISSION_DENIED`) on `auth_tokens/...` sessions across both WebRTC and WebSocket. Run configuration updates from a backend API-key session.
*   Revocation: Call `DELETE /v1beta/interactions/{id}/auth_tokens/{token}` (pass the hex suffix or full `auth_tokens/...` string in SDK calls) to invalidate a token early.

Python

```python
from datetime import datetime, timedelta, timezone
from google import genai

client = genai.Client(http_options={"api_version": "v1beta"})

# Create a token valid for 1 hour.
token = client.interactions.auth_tokens.create(
    interaction.id,
    expire_time=datetime.now(timezone.utc) + timedelta(hours=1),
    api_version="v1beta",
)
print("Token:", token.auth_token, "Expires:", token.expires_at)

# Revoke the token when no longer needed.
client.interactions.auth_tokens.delete(
    interaction.id,
    token.auth_token,
    api_version="v1beta",
)
```

JavaScript

```javascript
import { GoogleGenAI } from "@google/genai";

const ai = new GoogleGenAI({ apiVersion: "v1beta" });

const expireTime = new Date(Date.now() + 60 * 60 * 1000).toISOString();
const token = await ai.interactions.authTokens.create(interaction.id, {
  expire_time: expireTime,
  api_version: "v1beta",
});
console.log("Token:", token.auth_token, "Expires:", token.expires_at);

// Revoke the token when no longer needed.
await ai.interactions.authTokens.delete(interaction.id, token.auth_token, {
  api_version: "v1beta",
});
```

REST

```bash
# Mint an interaction-scoped token with a custom expire_time (RFC 3339).
curl -sS -X POST \
  "https://generativelanguage.googleapis.com/v1beta/interactions/${INTERACTION_ID}/auth_tokens" \
  -H "x-goog-api-key: $GEMINI_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"expire_time": "<RFC3339_TIMESTAMP>"}'

# Revoke a token (use the 64-char hex suffix without the auth_tokens/ prefix).
curl -sS -X DELETE \
  "https://generativelanguage.googleapis.com/v1beta/interactions/${INTERACTION_ID}/auth_tokens/${TOKEN_HEX}" \
  -H "x-goog-api-key: $GEMINI_API_KEY"
```

For `BidiGenerateContent` ephemeral tokens (`/v1beta/auth_tokens`), see [Ephemeral tokens](/docs/live-api/ephemeral-tokens).

## Configure voices, thinking, video, and tools {#configuration}

Configure voices, reasoning depth, tools, and audio settings when creating the interaction.

### Voice and language (`speech_config`) {#speech-config}

Pass `generation_config.speech_config` as either a flat `{ "voice": "...", "language": "..." }` object or a one-element array containing that object.

```json
{
  "generation_config": {
    "speech_config": [
      { "voice": "Fola", "language": "en-US" }
    ]
  }
}
```

Browse preset voice names in [Voice options](/docs/speech-generation#voices) or list available presets through `GET /v1beta/voices?type=prebuilt`. Gemini Live Duplex 1 is optimized for English with preset voices (for example, `"en-US"`, or omit `speech_config` to use the default voice `Fola`). Performance, consistency, and voice quality in other languages may vary.

### Reasoning depth (`thinking_level`) {#thinking-level}

Control background reasoning depth per session with `generation_config.thinking_level`:

*   `"minimal"`: Supported on `gemini-live-1` (default when omitted). Lowest latency for direct voice turns. Rejected with `INVALID_ARGUMENT` on `gemini-live-duplex-1`.
*   `"low"`: Enables background reasoning for tool calling, search grounding, and everyday multi-step tasks.
*   `"medium"`: Balanced background reasoning depth. Default on `gemini-live-duplex-1`.
*   `"high"`: Deepest background reasoning budget for multi-step planning, tutoring, and complex tool chains.

### Live video frames (`input.video.append`) {#live-video}

Stream camera or screen frames at up to 1 FPS over either WebSocket or the WebRTC `"events"` DataChannel using `input.video.append` (frames sent faster than 1 FPS per `stream_id` are dropped silently with no error event). Use 640x360 for camera feeds and up to 1280 px on the longest edge (720p, JPEG quality 0.8) for screen share so small text stays readable. Over WebRTC, prefer attaching a native video track directly to `InteractionWebRTCTransport` for screen share: the DataChannel rejects single JSON payloads above `pc.sctp.maxMessageSize` (64 KiB fallback; after ~33% base64 overhead, keep raw JPEGs under roughly 48 KiB).

When toggling video mid-session over WebRTC:

*   **Starting audio-only:** Connecting without a local video track sets up a `recvonly` video transceiver with no renegotiation API. To enable video mid-call without reconnecting, stream JPEG frames over the `"events"` DataChannel with `input.video.append`.
*   **Stopping video:** Stop or remove the WebRTC video track rather than calling `setVideoEnabled(false)` or setting `track.enabled = false` (muting keeps sending 1 FPS black frames, preventing video-off detection and keeping duration-billed sessions at the audio + video rate). Because there is no explicit `input.video.stop` event yet, after frames stop arriving duration billing drops back to audio-only after 1 second, while the model can take about 8 seconds of user speech/audio to recognize that video is off.

Python

```python
import base64

with open("frame.jpg", "rb") as f:
  jpeg_b64 = base64.b64encode(f.read()).decode("ascii")

await session.send(
    {
        "event_type": "input.video.append",
        "mime_type": "image/jpeg",
        "data": jpeg_b64,
    }
)
```

JavaScript

```javascript
import { readFileSync } from "node:fs";

const jpegBase64 = readFileSync("frame.jpg").toString("base64");

await session.send({
  event_type: "input.video.append",
  mime_type: "image/jpeg",
  data: jpegBase64,
});
```

### Async function calling and Google Search {#tools}

Declare custom functions or `{"type": "google_search"}` in `tools` when creating the interaction. On `gemini-live-1`, set `thinking_level` to `"low"`, `"medium"`, or `"high"` for background narration during multi-step tool calls. When the server emits a `function_call` event, execute the function asynchronously and return a `function_result` event matching `call_id` and `name`. On `gemini-live-duplex-1`, keep client tool calls short: tools taking longer than about 20 seconds to return `function_result` can cause repeated filler speech or invented results before the real response arrives.

Python

```python
WEATHER_TOOL = {
    "type": "function",
    "name": "get_weather",
    "description": "Get the current weather for a city.",
    "parameters": {
        "type": "object",
        "properties": {
            "location": {"type": "string", "description": "City name"},
        },
        "required": ["location"],
    },
}

interaction = await client.aio.interactions.create(
    model="gemini-live-1",
    store=False,
    system_instruction="Call get_weather when asked about weather.",
    tools=[WEATHER_TOOL, {"type": "google_search"}],
    generation_config={"thinking_level": "low"},
    api_version="v1beta",
)

# Inside your receive loop:
if event.event_type == "function_call":
  await session.send(
      {
          "event_type": "function_result",
          "call_id": event.call_id,
          "name": event.name,
          "is_error": False,
          "result": {
              "location": (getattr(event, "arguments", None) or {}).get(
                  "location", "San Francisco"
              ),
              "temperature": "66F",
              "condition": "Sunny",
          },
      }
  )
```

JavaScript

```javascript
const weatherTool = {
  type: "function",
  name: "get_weather",
  description: "Get the current weather for a city.",
  parameters: {
    type: "object",
    properties: {
      location: { type: "string", description: "City name" },
    },
    required: ["location"],
  },
};

const interaction = await ai.interactions.create({
  model: "gemini-live-1",
  store: false,
  system_instruction: "Call get_weather when asked about weather.",
  tools: [weatherTool, { type: "google_search" }],
  generation_config: { thinking_level: "low" },
  api_version: "v1beta",
});

// Inside your receive loop:
if (event.event_type === "function_call") {
  await session.send({
    event_type: "function_result",
    call_id: event.call_id,
    name: event.name,
    is_error: false,
    result: {
      location: event.arguments?.location ?? "San Francisco",
      temperature: "66F",
      condition: "Sunny",
    },
  });
}
```

### Mid-session updates (`interaction.update`) {#interaction-update}

On `gemini-live-1` sessions authenticated with an API key, you can overwrite `system_instruction` or `tools` mid-session without reconnecting. When `thinking_level` is `"low"`, `"medium"`, or `"high"`, declare at least one custom function at initial session creation if you plan to add or replace custom tools mid-session (sessions started with zero custom functions ignore tools added later under `"low"`/`"medium"`/`"high"` thinking; `"minimal"` or omitted thinking supports adding tools from a tool-less start). `interaction.update` is rejected on ephemeral `auth_tokens/...` sessions. On `gemini-live-duplex-1` API-key sessions, `system_instruction` and `google_search` updates are rejected, though custom-function `tools`-only updates are accepted.

Python

```python
await session.send(
    {
        "event_type": "interaction.update",
        "system_instruction": "Answer in one brief sentence.",
    }
)
```

JavaScript

```javascript
await session.send({
  event_type: "interaction.update",
  system_instruction: "Answer in one brief sentence.",
});
```

### Manual voice activity detection (WebSocket only) {#manual-vad}

By default, automatic VAD (`vad_mode: "auto"`) detects when the user starts and stops speaking. On `gemini-live-1`, you can tune automatic VAD via `generation_config.audio_config` fields: `start_of_speech_sensitivity` (`"low"` or `"high"`), `end_of_speech_sensitivity` (`"low"` or `"high"`), `prefix_padding_ms`, `silence_duration_ms`, and `activity_handling` (`"start_of_activity_interrupts"` or `"no_interruption"`).

For push-to-talk or custom client-side VAD on `gemini-live-1` WebSocket sessions, set `generation_config.audio_config.vad_mode` to `"manual"`. Stream audio continuously via `input.audio.append` (or buffer at least 300 ms of pre-roll locally for push-to-talk clients) and bracket user speech explicitly with `input.audio.activity_start` and `input.audio.activity_end`. Between turns, you can send `input.audio.stop` when muting the microphone to pause idle audio ingestion until the next `input.audio.append` without triggering a reply.

Python

```python
interaction = await client.aio.interactions.create(
    model="gemini-live-1",
    store=False,
    generation_config={
        "audio_config": {
            "input_stream": "audio/pcm;rate=16000",
            "vad_mode": "manual",
        },
    },
    api_version="v1beta",
)

async with client.aio.interactions.connect(
    interaction.id, api_version="v1beta"
) as session:
  await session.send({"event_type": "input.audio.activity_start"})
  # Stream PCM chunks with input.audio.append while the user holds talk...
  await session.send(
      {
          "event_type": "input.audio.append",
          "data": pcm_chunk_b64,
      }
  )
  await session.send({"event_type": "input.audio.activity_end"})
```

JavaScript

```javascript
const interaction = await ai.interactions.create({
  model: "gemini-live-1",
  store: false,
  generation_config: {
    audio_config: {
      input_stream: "audio/pcm;rate=16000",
      vad_mode: "manual",
    },
  },
  api_version: "v1beta",
});

const session = await ai.interactions.connect(interaction.id, {
  transport: "websocket",
  api_version: "v1beta",
});

await session.send({ event_type: "input.audio.activity_start" });
// Stream PCM chunks with input.audio.append while the user holds talk...
await session.send({
  event_type: "input.audio.append",
  data: pcmChunkBase64,
});
await session.send({ event_type: "input.audio.activity_end" });
```

> **Warning:**
> 
> Manual VAD is supported on `gemini-live-1` WebSocket sessions only. `POST /v1beta/interactions` accepts `vad_mode: "manual"` on `gemini-live-1`, but calling `POST /v1beta/interactions/{id}:webrtc` returns HTTP `400` (`INVALID_ARGUMENT`). Setting automatic-VAD tuning fields (`start_of_speech_sensitivity`, `end_of_speech_sensitivity`, `prefix_padding_ms`, `silence_duration_ms`) alongside `vad_mode: "manual"` returns `INVALID_ARGUMENT`, and `gemini-live-duplex-1` does not support manual VAD or custom VAD knobs.

## Handle server reconnection {#reconnection}

Long-running server tasks restart periodically for maintenance. Before closing a connection cleanly (WebSocket code `1000`, or DataChannel close over WebRTC), the server sends an `interaction.requires_reconnection` event.

Reconnection is **client-driven** (the SDK does not reconnect automatically). Live Interactions resumes directly with `interaction.id` (there is no separate `sessionResumption` handle as on `BidiGenerateContent`). When your receive loop sees `interaction.requires_reconnection`, wait for the current connection to close cleanly or call `session.detach()`, then open a fresh connection to the same `interaction.id` with `interactions.connect`.

*   **WebSocket:** Calling `interactions.connect` opens a new WebSocket and sends `interaction.connect` automatically. On a mid-stream WebSocket reconnect to a warm session, `output.audio.start` is not re-emitted; output audio resumes directly as `output.audio.append` chunks in the default `audio/pcm;rate=24000` format.
*   **WebRTC:** Keep your local `MediaStream` tracks alive (do not stop them during reconnect), call `session.detach()`, and call `ai.interactions.connect(interactionId, { transport, api_version: "v1beta" })` again. Reusing the same `InteractionWebRTCTransport` instance (or passing a new one bound to the same `MediaStream` and `<audio>` element) tears down the previous `RTCPeerConnection` and performs a fresh `:webrtc` SDP offer/answer handshake. Because `auth_tokens/...` are reusable until expiration, browser clients can reconnect with the same token if it has not expired (or mint a fresh token from your backend if needed).
*   **Total session duration:** Live Interactions manages context compaction automatically server-side and has no 15-minute audio or 2-minute audio-video session cutoff. Individual connections drain periodically (up to 60 minutes per stream leg, often shorter during server maintenance). Because Live Interactions requires `"store": false`, in-memory session state for a single `interaction.id` lasts up to **24 hours** from creation while active and does not survive host task restarts. Without a connected client, `gemini-live-1` retains disconnected in-memory state for up to **1 hour** (suspending idle streams automatically), whereas idle or detached `gemini-live-duplex-1` sessions terminate after the **60-second** `session_idle_timeout`.

JavaScript (WebRTC)

```javascript
import { GoogleGenAI, InteractionWebRTCTransport } from "@google/genai";

async function runWebRtcWithReconnect(authToken, interactionId, audioEl) {
  const ai = new GoogleGenAI({ apiKey: authToken, apiVersion: "v1beta" });
  const mediaStream = await navigator.mediaDevices.getUserMedia({
    audio: {
      echoCancellation: true,
      noiseSuppression: true,
      autoGainControl: true,
    },
  });
  const transport = new InteractionWebRTCTransport({
    mediaStream,
    audioElement: audioEl,
  });

  try {
    while (true) {
      let reconnect = false;
      // Each call performs a fresh :webrtc SDP offer/answer exchange.
      const session = await ai.interactions.connect(interactionId, {
        transport,
        api_version: "v1beta",
      });
      for await (const event of session.receive()) {
        if (event.event_type === "interaction.requires_reconnection") {
          reconnect = true;
          session.detach();
          break;
        }
        if (event.event_type === "interaction.completed") {
          return;
        }
        if (event.event_type === "error") {
          console.error("Server error:", event.error);
          return;
        }
      }
      if (!reconnect) return;
    }
  } finally {
    // Stop local tracks only when the session ends, not during reconnects.
    for (const track of mediaStream.getTracks()) track.stop();
  }
}
```

Python (WebSocket)

```python
async def run_with_reconnect(client, interaction_id: str) -> None:
  while True:
    reconnect = False
    async with client.aio.interactions.connect(
        interaction_id, api_version="v1beta"
    ) as session:
      async for event in session.receive():
        if event.event_type == "interaction.requires_reconnection":
          reconnect = True
          break
        if event.event_type == "interaction.completed":
          return
    if not reconnect:
      return
```

JavaScript (WebSocket)

```javascript
async function runWithReconnect(ai, interactionId) {
  while (true) {
    let reconnect = false;
    const session = await ai.interactions.connect(interactionId, {
      transport: "websocket",
      api_version: "v1beta",
    });
    for await (const event of session.receive()) {
      if (event.event_type === "interaction.requires_reconnection") {
        reconnect = true;
        session.detach();
        break;
      }
      if (event.event_type === "interaction.completed") {
        return;
      }
    }
    if (!reconnect) return;
  }
}
```

## REST endpoints reference {#rest-endpoints}

All Live Interactions HTTP and WebSocket endpoints run under `https://generativelanguage.googleapis.com/v1beta` (`wss://` for WebSockets).

<table>
<thead>
<tr>
<th>

Method and path

</th>
<th>

Auth

</th>
<th>

Purpose

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

`POST /v1beta/interactions`

</th>
<th>

API key

</th>
<th>

Creates a live interaction when `input` is omitted, or seeds initial context silently on `gemini-live-1` and `gemini-live-duplex-1` when passing `input` with `input_mode: "silent"`. Set `model`, `"store": false`, and optional `system_instruction`, `tools`, and `generation_config`. Returns `{ "id": "..." }`.

</th>
</tr>
<tr>
<td>

`POST /v1beta/interactions/{id}/auth_tokens`

</td>
<td>

API key

</td>
<td>

Mints a reusable ephemeral token scoped to `{id}`. Optional body `{ "expire_time": "<RFC3339>" }` (30 min default, 20 h max). Returns `{ "auth_token": "auth_tokens/...", "expires_at": "..." }`.

</td>
</tr>
<tr>
<td>

`DELETE /v1beta/interactions/{id}/auth_tokens/{token}`

</td>
<td>

API key

</td>
<td>

Revokes an active ephemeral token for `{id}`. Pass the 64-character hex suffix in `{token}`.

</td>
</tr>
<tr>
<td>

`POST /v1beta/interactions/{id}:webrtc`

</td>
<td>

`auth_token` or API key

</td>
<td>

Exchanges a client SDP offer (`{ "offer_sdp": "..." }`) for a server SDP answer (`{ "answer_sdp": "..." }`) to establish RTP media tracks and the `"events"` DataChannel.

</td>
</tr>
<tr>
<td>

`WSS /v1beta/interactions/live`

</td>
<td>

`x-goog-api-key` header or `?auth_token=...`

</td>
<td>

Bidirectional WebSocket stream for raw JSON client and server events. Connect to a pre-created session with `interaction.connect`, or create directly with `interaction.create`.

</td>
</tr>
</tbody>
</table>

## Wire events reference {#wire-events}

### Client-to-server events {#client-events}

<table>
<thead>
<tr>
<th>

Event type

</th>
<th>

Transport

</th>
<th>

Key fields and purpose

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

`interaction.create`

</th>
<th>

WebSocket

</th>
<th>

Creates a live session directly over WebSocket (`model`, `"store": false`, `system_instruction`, `tools`, `generation_config`). Not needed when pre-creating via REST and calling `interactions.connect`.

</th>
</tr>
<tr>
<td>

`interaction.connect`

</td>
<td>

WebSocket

</td>
<td>

Attaches a WebSocket client to a pre-created interaction (`id`). Sent automatically by `interactions.connect`.

</td>
</tr>
<tr>
<td>

`interaction.update`

</td>
<td>

WebSocket, WebRTC (API key only)

</td>
<td>

Overwrites `system_instruction` or `tools` mid-session on `gemini-live-1` (under `"low"`/`"medium"`/`"high"` thinking, declare at least one custom function at setup to update tools mid-session). On `gemini-live-duplex-1`, rejects `system_instruction` and `google_search` updates, though custom-function `tools`-only updates are accepted. Rejected on `auth_tokens/...` sessions.

</td>
</tr>
<tr>
<td>

`interaction.complete`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Requests clean completion of the interaction on the server. Wait for `interaction.completed` before closing.

</td>
</tr>
<tr>
<td>

`interaction.cancel`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Aborts active inference and ends the interaction immediately.

</td>
</tr>
<tr>
<td>

`interaction.disconnect`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Detaches the local client connection without immediately ending the server-side interaction (`gemini-live-1` retains detached state up to 1 hour; `gemini-live-duplex-1` terminates after the 60-second `session_idle_timeout`).

</td>
</tr>
<tr>
<td>

`input`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Sends a discrete text or inline multimodal turn (`content`). Supported on `gemini-live-1` only.

</td>
</tr>
<tr>
<td>

`input.audio.append`

</td>
<td>

WebSocket only

</td>
<td>

Streams a base64-encoded 16 kHz, 16-bit mono PCM chunk (`data`). Format is set via `generation_config.audio_config.input_stream`.

</td>
</tr>
<tr>
<td>

`input.audio.activity_start`

</td>
<td>

WebSocket only

</td>
<td>

Marks start of user speech in `vad_mode: "manual"` on `gemini-live-1`.

</td>
</tr>
<tr>
<td>

`input.audio.activity_end`

</td>
<td>

WebSocket only

</td>
<td>

Marks end of user speech and triggers a reply in `vad_mode: "manual"` on `gemini-live-1`.

</td>
</tr>
<tr>
<td>

`input.audio.stop`

</td>
<td>

WebSocket only

</td>
<td>

Signals an optional microphone pause or mute on `gemini-live-1` without triggering a manual-VAD turn. Avoid on `gemini-live-duplex-1`.

</td>
</tr>
<tr>
<td>

`input.video.append`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Streams a base64 JPEG video or screen frame at up to 1 FPS (`mime_type: "image/jpeg"`, `data`, optional `stream_id`).

</td>
</tr>
<tr>
<td>

`function_result`

</td>
<td>

WebSocket, WebRTC

</td>
<td>

Returns the result of a client tool call (`call_id`, `name`, `is_error`, `result`).

</td>
</tr>
</tbody>
</table>

### Server-to-client events {#server-events}

<table>
<thead>
<tr>
<th>

Event type

</th>
<th>

Key fields and purpose

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

`interaction.created`

</th>
<th>

Confirms live session creation over WebSocket (`interaction_id`).

</th>
</tr>
<tr>
<td>

`interaction.connected`

</td>
<td>

Confirms client attachment to an existing live interaction over WebSocket or the WebRTC `"events"` DataChannel (omits `interaction_id`).

</td>
</tr>
<tr>
<td>

`interaction.status_update`

</td>
<td>

Reports lifecycle status transitions (`status`: `"in_progress"`, `"requires_action"`, `"idle"`, `"completed"`, `"failed"`, `"cancelled"`). On duration-billed models (`gemini-live-duplex-1`), also carries cumulative usage statistics.

</td>
</tr>
<tr>
<td>

`interaction.requires_reconnection`

</td>
<td>

Warns that the current server task is draining. Reconnect with `interaction.connect` using the same `interaction.id` after the current connection closes cleanly (code `1000`) or detaches.

</td>
</tr>
<tr>
<td>

`interaction.completed` / `interaction.cancelled`

</td>
<td>

Terminal lifecycle acknowledgements confirming the interaction ended on the server (also carrying final cumulative usage on duration-billed models).

</td>
</tr>
<tr>
<td>

`output.audio.start` / `.append` / `.stop`

</td>
<td>

Streams 24 kHz 16-bit mono PCM audio over WebSocket (`mime_type`, `stream_id`, base64 `data`). `output.audio.stop` ends an individual output audio stream rather than an entire multi-segment thinking turn; when `thinking_level` is `"low"`, `"medium"`, or `"high"`, wait for `interaction.status_update` with `status: "idle"` to detect turn completion.

</td>
</tr>
<tr>
<td>

`output.transcript.start` / `.delta` / `.stop`

</td>
<td>

Streams incremental transcripts keyed by `transcript_id`, `source` (`"user"` or `"model"`), `transcription_type` (`"interim"` or `"final"`), and `text`.

</td>
</tr>
<tr>
<td>

`output.interrupted`

</td>
<td>

Signals that user speech interrupted model output so the client can flush buffered audio. Emitted on `gemini-live-1`; intentionally omitted on `gemini-live-duplex-1`.

</td>
</tr>
<tr>
<td>

`function_call`

</td>
<td>

Requests asynchronous execution of a declared client tool (`call_id`, `name`, `arguments`).

</td>
</tr>
<tr>
<td>

`step.start` / `step.delta` / `step.stop`

</td>
<td>

Streams structured execution step updates (such as thought or text deltas when emitted). Sessions can also emit `step.*` events echoing client user inputs or video frames (or empty `step.start` / `step.stop` wrappers over WebRTC); safely ignore unrecognized or non-model `step.*` events.

</td>
</tr>
<tr>
<td>

`usage_update`

</td>
<td>

Reports incremental per-turn token usage deltas on token-billed models (`gemini-live-1`). Duration-billed models (`gemini-live-duplex-1`) do not emit raw `usage_update` events and instead report cumulative usage on `interaction.status_update` and terminal events.

</td>
</tr>
<tr>
<td>

`error`

</td>
<td>

Delivers protocol or runtime errors (`error.code`, `error.message`).

</td>
</tr>
</tbody>
</table>

## Limitations {#limitations}

*   **Storage and session retention:** Live Interactions sessions require `"store": false` and do not support `previous_interaction_id` or cross-session persistence (create-time silent history seeding is supported on both `gemini-live-1` and `gemini-live-duplex-1` by passing `input` with `input_mode: "silent"`). See [Zero data retention](/docs/zdr) for ZDR guidance.
*   **Third-party voice plugins:** For [third-party partner integrations](/docs/live-api#partner-integrations), use [Gemini Live 1](/docs/live-api/get-started-sdk) or [Gemini 4 Live](/docs/models/gemini-4-live) on `BidiGenerateContent`.
*   **Inline multimodal inputs:** On `gemini-live-1`, discrete `input` turns support text and inline base64 media only (File API URIs are not supported). `gemini-live-duplex-1` supports streaming audio, 1 FPS video, and create-time silent history seeding (`input` + `input_mode: "silent"`), with no mid-session discrete text turns.
*   **Connection lifetime and idle behavior:** Live Interactions has no 15-minute audio or 2-minute audio-video cutoff, but individual connections are periodically drained (always handle `interaction.requires_reconnection` to reconnect to the same active `interaction.id`). In-memory session state lasts up to 24 hours from creation while active and does not survive host task restarts. On `gemini-live-1`, idle connections suspend the underlying model stream automatically and resume on new client input, and detached in-memory state lasts up to **1 hour** without a connected client. On `gemini-live-duplex-1`, idle or detached sessions terminate after the **60-second** `session_idle_timeout` (direct WebSocket clients must keep streaming continuous zero-PCM keepalive chunks so full-duplex inference does not stall or time out).
*   **Single active client:** Each live `interaction.id` allows one attached transport at a time. Wait for the previous connection to close or detach before reconnecting.

## What's next {#whats-next}

*   Learn full-duplex peer design patterns, Rolling Captions, and WebSocket silence keepalive in the [Full-duplex guide (Gemini Live Duplex 1)](/docs/live-api/duplex).
*   Compare models side by side in [Choosing a Live model](/docs/live-api#choose-a-model) and [Live API capabilities](/docs/live-api/capabilities#model-comparison).
*   Review model specs and limits for [Gemini Live 1](/docs/models/gemini-live-1) and [Gemini Live Duplex 1](/docs/models/gemini-live-duplex-1).
*   Browse WebRTC and WebSocket starter apps in the [Gemini Live API examples repository](https://github.com/google-gemini/gemini-live-api-examples).

