On this page

## Overview​

The Realtime TTS API is a WebSocket endpoint for real-time text-to-speech synthesis. It accepts text incrementally and returns synthesized audio as base64-encoded chunks with minimal latency.

## Connection​

Connect to the endpoint below, passing your API Key as the `token` query parameter (or in the `Authorization` header):

- `wss://stream.palabra.ai/tts-api/v1/text-to-speech/stream?token={API_KEY}` (Europe)

- `wss://stream.us.palabra.ai/tts-api/v1/text-to-speech/stream?token={API_KEY}` (United States)

info

Rate limit: 20 new connections per minute per token.

## TTS Session Lifecycle​

- Connect to the WebSocket endpoint.

- Send an `init` message with voice and output settings.

- Send `text` messages. Mark the final chunk of each sentence with `is_eos: true`.

- Receive `audio_chunk` messages with base64-encoded audio.

- Send `cancel` anytime to stop synthesis.

The session persists until you disconnect. Settings from `init` apply to the entire session and can be overridden in individual `text` messages.

For each independent generation, open a new WebSocket connection and send a new `init` message. Reuse the session for chunks and sentences that should share speech context.

## Supported Languages​

Code
Language

 | `ar`
 | Arabic

 | `ar-egyptian`
 | Arabic (Egyptian)

 | `ar-gulf`
 | Arabic (Gulf)

 | `ar-levantine`
 | Arabic (Levantine)

 | `ar-maghrebi`
 | Arabic (Maghrebi)

 | `zh`
 | Chinese

 | `cs`
 | Czech

 | `da`
 | Danish

 | `nl`
 | Dutch

 | `en`
 | English

 | `en-us`
 | English (American)

 | `en-gb`
 | English (British)

 | `fi`
 | Finnish

 | `fr`
 | French

 | `fr-ca`
 | French (Canadian)

 | `fr-eu`
 | French (European)

 | `de`
 | German

 | `el`
 | Greek

 | `he`
 | Hebrew

 | `hi`
 | Hindi

 | `hu`
 | Hungarian

 | `id`
 | Indonesian

 | `it`
 | Italian

 | `ja`
 | Japanese

 | `ko`
 | Korean

 | `pl`
 | Polish

 | `pt`
 | Portuguese

 | `pt-eu`
 | Portuguese (European)

 | `pt-la`
 | Portuguese (Latin American)

 | `ro`
 | Romanian

 | `ru`
 | Russian

 | `sk`
 | Slovak

 | `es`
 | Spanish

 | `es-eu`
 | Spanish (European)

 | `es-la`
 | Spanish (Latin American)

 | `sv`
 | Swedish

 | `tr`
 | Turkish

 | `uk`
 | Ukrainian

 | `vi`
 | Vietnamese

## Client → Server Messages​

### `init`​

Must be sent once, immediately after connecting.

```
{
  "type": "init",
  "language": "en",
  "model": "auto",
  "voice_options": {
    "voice_id": "default_low",
    "deaccent_strength": 0.0
  },
  "output": {
    "format": "pcm",
    "sample_rate": 24000
  }
}

```

Field
Type
Required
Default
Description

 | `language`
 | string
 | ✓
 | —
 | One of the supported language codes, such as `en` or `ar-egyptian`.

 | `model`
 | string
 | —
 | `auto`
 | TTS model ID. Use `auto` to select the best model for the language.

 | `voice_options`
 | object
 | ✓
 | —
 | Voice configuration. See fields below.

 | `output`
 | object
 | —
 | —
 | Output audio settings. See fields below.

#### `voice_options`​

Field
Type
Required
Default
Description

 | `voice_id`
 | string
 | ✓
 | —
 | Voice identifier. Use `"default_low"` or `"default_high"` values for the language's default voice, or the ID of any built-in voice or a voice you've cloned.

 | `deaccent_strength`
 | float
 | —
 | `0.0`
 | Range: `0.0`–`1.0`. Cloned voices can carry over an accent from the sample's original language and speak `language` with it — most commonly an English accent, regardless of what language the sample was cloned from. This shifts the voice's embedding toward the native voice cluster of chosen `language` to reduce that accent. `0.0` disables the effect; `1.0` applies it fully. Raise it if a cloned voice sounds accented; values between `0.0` and `1.0` keep part of the accent.

#### `output`​

Field
Type
Required
Default
Description

 | `format`
 | string
 | —
 | `pcm`
 | Output audio format. One of `pcm`, `mp3`, `wav`.

 | `sample_rate`
 | integer
 | —
 | `24000`
 | Output sample rate in Hz. Range: `8000`–`48000`.

### `text`​

Send a chunk of text to synthesize. Split text that exceeds the per-message limit into multiple `text` messages. Mark the last chunk of each sentence with `is_eos: true`.

Voice options can be overridden per message — only the fields you supply are changed.

```
{
  "type": "text",
  "text": "Hello, how can I help you today?",
  "is_eos": true
}

```

```
{
  "type": "text",
  "text": "This part is spoken in another voice.",
  "is_eos": true,
  "voice_options": {
    "voice_id": "default_high"
  }
}

```

Field
Type
Required
Default
Description

 | `text`
 | string
 | ✓
 | —
 | Text to synthesize. Maximum 4,096 Unicode code points per message.

 | `generation_id`
 | string
 | —
 | —
 | Optional client-supplied ID (4–256 chars). If set, it's returned as `generation_id` on the resulting `audio_chunk` messages so you can correlate output with this request. If omitted, the server assigns one.

 | `is_eos`
 | boolean
 | —
 | `false`
 | End of sentence. When `true`, finalizes speech synthesis for the provided sentence.

 | `voice_options`
 | object
 | —
 | —
 | Override of session voice options for this and subsequent messages.

 | `reset_context`
 | boolean
 | —
 | `false`
 | When `true`, the model drops the context accumulated from previous texts and starts this text fresh. See Speech context.

#### Speech context​

Within a session, the model uses previously spoken text to maintain intonation and pacing across sentences, including after `is_eos: true`. To clear speech context while keeping the current connection and session settings, set `reset_context: true` on the first `text` message of the new passage.

```
{
  "type": "text",
  "text": "Let's move on to the next question.",
  "is_eos": true,
  "reset_context": true
}

```

- The reset applies once, to this message. Following texts build their context from it again — send `reset_context` only where a new passage begins.

- A new session always starts with a clean context.

- After a `cancel` (for example, when the listener interrupts), set `reset_context: true` on the next text if the new reply should not continue the interrupted one.

### `cancel`​

Stop the current synthesis immediately. The session stays open — you can send new `text` messages right after.

```
{
  "type": "cancel"
}

```

## Server → Client Messages​

### `init_response`​

Sent once in reply to `init` when the session has been set up. Wait for it before relying on the session settings.

### `audio_chunk`​

Sent as audio is generated. Each message contains a base64-encoded audio chunk in the format specified in `init.output.format`.

```
{
  "message_type": "audio_chunk",
  "data": {
    "audio": "Y3VyaW91cyBtaW5kcyB0aGluayBhbGlrZQ==",
    "size": 9600,
    "generation_id": "1a2b3c4d",
    "last_chunk": false,
    "chunk_generation_delta": 120,
    "audio_len": 0.2
  }
}

```

Field
Type
Description

 | `data.audio`
 | string
 | Base64-encoded audio data.

 | `data.size`
 | integer
 | Size of the decoded audio in bytes.

 | `data.generation_id`
 | string
 | ID of the generation this chunk belongs to. Echoes the `generation_id` you sent in the `text` message, or a server-assigned value if you didn't. Use it to correlate chunks with a specific request.

 | `data.last_chunk`
 | boolean
 | `true` on the final chunk of a generation — synthesis for that sentence is complete. Lets you detect the end without guessing.

 | `data.chunk_generation_delta`
 | integer (optional)
 | Latency metric: milliseconds elapsed from the start of the generation to the moment this chunk was produced. Omitted when the backend reports no timing for the chunk — in particular on the final end-of-generation marker (see `last_chunk`). Informational only.

 | `data.audio_len`
 | number (optional)
 | Duration of this chunk's audio in seconds. Present on every chunk that carries audio; omitted on the final end-of-generation marker, which carries no audio.

### `cancelled`​

Sent in reply to `cancel` once the current synthesis has been stopped. Audio chunks that arrive after it can be discarded.

### `warning`​

A non-fatal notice about the session or a request. The session stays open and synthesis continues.

### `error`​

Sent on session-level or synthesis errors.

```
{
  "message_type": "error",
  "data": {
    "code": "SERVICE_UNAVAILABLE",
    "desc": "Speech synthesis timed out. Please try again."
  }
}

```

Code
Retryable
Description

 | `SERVICE_UNAVAILABLE`
 | ✓
 | Synthesis service issue. Wait and retry.

 | `SERVER_ERROR`
 | ✗
 | Server-side synthesis failure that is not retryable.

 | `UNKNOWN_ERROR`
 | ✗
 | Unexpected, unhandled internal error. Contact support if it persists.

 | `BAD_REQUEST`
 | ✗
 | Incoming message is not valid JSON or not valid UTF-8. The session stays open.

 | `BAD_PARAM`
 | ✗
 | A parameter has an invalid or unsupported value. See `desc` for details.

 | `VALIDATION_ERROR`
 | ✗
 | Invalid message field. See `desc` for details.

 | `CONFLICT`
 | ✗
 | Session already initialised. Reconnect to change settings.

 | `SESSION_NOT_FOUND`
 | ✗
 | Send `init` before sending text.

 | `VOICE_NOT_FOUND`
 | ✗
 | The `voice_id` does not exist or is not available to your account.

 | `UNAUTHORIZED`
 | ✗
 | API Key or access token missing, invalid, or expired.

 | `QUOTA_EXCEEDED`
 | ✗
 | Your account has run out of available usage. Top up or upgrade your plan to continue.

 | `RATE_LIMIT_EXCEEDED`
 | ✓
 | Text-message rate limit exceeded (max 50 messages per second). The session stays open — wait briefly and retry.

Two independent limits

- Connections — max 20 new connections per minute per token. Exceeding this does not produce a `RATE_LIMIT_EXCEEDED` message: the server closes the WebSocket with code `1008` (policy violation) and reason `Connection rate limit exceeded`. Wait before reconnecting.

- Text messages — max 50 `text` messages per second. Exceeding this returns an `error` with code `RATE_LIMIT_EXCEEDED` and keeps the session open.

## Output formats​

Format
Description

 | `pcm`
 | Raw 16-bit signed PCM, little-endian. No container. Best for real-time playback — schedule each chunk immediately as it arrives.

 | `mp3`
 | MPEG Layer 3 compressed audio. Collect all chunks and decode together.

 | `wav`
 | PCM with RIFF/WAVE container. Collect all chunks and decode together.

Real-time PCM playback

Decode each `data.audio` as base64 → `Uint8Array` → `Int16Array` (little-endian) → `Float32Array`, create an `AudioBuffer` and schedule with `AudioBufferSourceNode.start(nextTime)` — accumulating `nextTime += audioBuffer.duration` after each chunk for gapless playback.

## Best quality and testing​

Use these settings when each text is complete before you send it — for example, pre-written sentences, offline voice-over or quality tests — and natural intonation matters more than time to first audio.

- Send each utterance in one `text` message. The API also accepts text in small chunks for live streaming, but intonation is best when the model sees the whole utterance and can plan it. Don't split a sentence across messages.

- Set `is_eos: true` on that message. It tells the model that no more text follows, so it can close the intonation naturally.

- Start each independent text fresh. Within a session, the model carries speech context over from previous texts. For texts that are unrelated to each other, such as separate test samples, open a new session for each one, or keep the session and send each new text with both `is_eos: true` and `reset_context: true`.

- Send only the required parameters. In `init`, set `language`, `voice_options.voice_id` and, if you need a specific audio format, `output`. Leave out `model` and `voice_options.deaccent_strength`: the server then applies the recommended values for the language and always uses the current best model.

For the default voices, use `default_high` (female) or `default_low` (male). Choose the accent with the language code, for example `en-us` for American English or `en-gb` for British English.

Testing and benchmarks

- The session is ready once the server returns `init_response`. To measure time to first audio, send the text after `init_response` and start the clock at that moment, so the result does not include connection and session setup.

- A session synthesizes one text at a time, and texts sent while one is in progress wait in a queue. To measure each sample on its own, send the next text after the previous one has returned `last_chunk`.

- New connections are limited to 20 per minute per token. For larger test sets, reuse one session with `reset_context: true` instead of reconnecting for every sample.

### Example — independent texts in one session​

This example synthesizes several unrelated texts in one session, following the settings above.

```
import asyncio, json, base64, websockets

WS_TTS_URL = "wss://stream.palabra.ai/tts-api/v1/text-to-speech/stream"
API_KEY = ""  # create one at https://platform.palabra.ai/api-keys

SAMPLES = [
    "The quarterly report is due on Friday, so please send me your numbers by Wednesday.",
    "Turn left at the second traffic light, and the museum will be on your right.",
    "Thank you for calling. All of our agents are busy right now, so please stay on the line.",
]

async def next_message(ws):
    data = json.loads(await ws.recv())
    if data.get("message_type") == "error":
        raise RuntimeError(f"{data['data']['code']}: {data['data']['desc']}")
    return data

async def main():
    async with websockets.connect(f"{WS_TTS_URL}?token={API_KEY}") as ws:
        # 1. Only the required settings: the server picks the model and deaccent strength
        await ws.send(json.dumps({
            "type": "init",
            "language": "en-us",
            "voice_options": {"voice_id": "default_low"},
            "output": {"format": "pcm", "sample_rate": 24000},
        }))

        # 2. The session is ready once init_response arrives
        while (await next_message(ws)).get("message_type") != "init_response":
            pass

        for i, text in enumerate(SAMPLES):
            # 3. The whole sample in one message: is_eos closes it,
            #    reset_context keeps it independent of the previous sample
            await ws.send(json.dumps({
                "type": "text",
                "text": text,
                "is_eos": True,
                "reset_context": True,
            }))

            # 4. Collect this sample's audio until last_chunk
            audio = bytearray()
            while True:
                data = await next_message(ws)
                if data.get("message_type") != "audio_chunk":
                    continue
                chunk = data["data"]
                if chunk.get("audio"):  # the final marker carries no audio
                    audio.extend(base64.b64decode(chunk["audio"]))
                if chunk.get("last_chunk"):
                    break

            with open(f"sample_{i}.pcm", "wb") as f:
                f.write(audio)
            # Play: ffplay -f s16le -ar 24000 -ac 1 sample_0.pcm

asyncio.run(main())

```

## Example — streaming from an LLM​

This example shows how sentences split into chunks can be streamed to the TTS API as they arrive from an LLM.

```
import asyncio, json, base64, websockets

WS_TTS_URL = "wss://stream.palabra.ai/tts-api/v1/text-to-speech/stream"
API_KEY = ""  # create one at https://platform.palabra.ai/api-keys

SENTENCES = [
    (
        "The sun was setting over the mountains,",
        "casting long golden shadows across the valley below.",
    ),
    (
        "Birds were returning to their nests,",
        "filling the air with their evening songs.",
    ),
    (
        "A gentle breeze moved through the tall grass,",
        "creating waves that rippled toward the horizon.",
    ),
]

async def main():
    url = f"{WS_TTS_URL}?token={API_KEY}"

    async with websockets.connect(url) as ws:
        # 1. Initialise the session
        await ws.send(json.dumps({
            "type": "init",
            "language": "en",
            "model": "auto",
            "voice_options": {
                "voice_id": "default_low",
                "deaccent_strength": 0.0,
            },
            "output": {
                "format": "pcm",
                "sample_rate": 24000,
            }
        }))

        # 2. Send each sentence chunk by chunk, is_eos=True on the last chunk of each sentence
        for sentence in SENTENCES:
            for k, chunk in enumerate(sentence):
                await ws.send(json.dumps({
                    "type": "text",
                    "text": chunk,
                    "is_eos": k == len(sentence) - 1,
                }))

        # 3. Collect audio until every sentence has signalled last_chunk
        audio = bytearray()
        done = 0
        async for raw in ws:
            data = json.loads(raw)
            if data.get("message_type") == "audio_chunk":
                chunk = data["data"]
                if chunk.get("audio"):  # the final marker carries no audio
                    audio.extend(base64.b64decode(chunk["audio"]))
                print(f"Chunk: {chunk.get('size', 0)} bytes, total: {len(audio)}")
                if chunk.get("last_chunk"):
                    done += 1
                    if done == len(SENTENCES):  # all sentences finished
                        break
            elif data.get("message_type") == "error":
                print(f"Error: {data['data']['code']} — {data['data']['desc']}")
                break

        print(f"Total: {len(audio)} bytes")
        with open("output.pcm", "wb") as f:
            f.write(audio)
        # Play: ffplay -f s16le -ar 24000 -ac 1 output.pcm

asyncio.run(main())

```
