# Compare STT Endpoints
Source: https://docs.cartesia.ai/use-the-api/stt/compare-endpoints

There are 3 ways to integrate with Cartesia's speech-to-text API

Cartesia has three ways to transcribe speech. Most voice agents should start with Realtime STT (Auto), which detects the end of each turn for you.

## Overview

### Realtime STT (Auto)

[Realtime STT (Auto)](/api-reference/stt/turns/websocket) (`/stt/turns/websocket`) streams audio over a WebSocket and has built-in turn detection. A **user turn** is one stretch of user speech that your app responds to once. We call this endpoint **Auto** because our model decides when each user turn is over.

### Realtime STT (Manual)

[Realtime STT (Manual)](/api-reference/stt/websocket) (`/stt/websocket`) is for apps that already run their own voice activity detection (VAD), which tells speech apart from silence and noise. This endpoint gives you tight control over when transcripts come back. When the user stops speaking, send `"finalize"`. The model then returns the rest of the transcript right away. We call this endpoint **Manual** because your app decides when each user turn is over.

### Batch STT

[Batch STT](/api-reference/stt/transcribe) (`/stt`) transcribes pre-recorded audio in a single request. It takes the whole recording at once, while the realtime endpoints only take audio at the speed it's spoken: one second of audio per second.

## Comparison

| | Realtime STT (Auto) `/stt/turns/websocket` | Realtime STT (Manual) `/stt/websocket` | Batch STT `/stt` |
| - | - | - | - |
| Transport | WebSocket | WebSocket | HTTP file upload |
| Best for | Natural back-and-forth voice agents | Explicit turn control | Pre-recorded files and offline jobs |
| Supported models | `ink-2`, `ink-preview` | All | `ink-whisper` only |
| Who handles VAD? | Cartesia | Your app | N/A |
| Who decides when a user turn is complete? | Cartesia | Your app | N/A |
| Do you send `finalize`? | No | Yes. It's essential for low latency | No |
| Audio input | Chunked stream | Chunked stream | Complete file |
| What comes back? | Turn events with **complete user turn transcripts** | **Transcript deltas** as they become available | One complete transcript |
| [Word timestamps](/use-the-api/stt/word-timestamps) | `ink-preview` | `ink-preview`, `ink-whisper` | `ink-whisper` |
| [Detected languages](/use-the-api/stt/languages#detected-languages) | `ink-preview`, on each turn | `ink-preview`, on `flush_done` and `done` | No |
| [Language hints](/use-the-api/stt/languages#language-hints) | `ink-preview` | `ink-preview` | No |
| [Change keyterms and hints mid-stream](/use-the-api/stt/keyterms#change-keyterms-mid-stream) | `ink-preview` | `ink-preview` | No |

> [!NOTE]
>
> `ink-2` supports English, French, Hindi, Japanese, and Spanish. `ink-preview` supports [44 languages](/use-the-api/stt/languages). Neither needs a `language` parameter. Only `ink-preview` reports [detected languages](/use-the-api/stt/languages#detected-languages).

## How to decide

* **Building a voice agent:** start with [Realtime STT (Auto)](/api-reference/stt/turns/websocket).
* **Your app already knows when to start and stop transcribing,** or you want tight control over when transcripts come back: use [Realtime STT (Manual)](/api-reference/stt/websocket), and send `"finalize"` whenever the user stops speaking.

## Where to go next

> [card] [Understand turn detection](/use-the-api/stt/turns)
>
> See how user turn events work in voice agents

> [card] [Troubleshoot model behavior](/use-the-api/stt/troubleshooting/index)
>
> Transcription errors, high latency, server errors

> [card] [Check out some code examples](/examples/stt-auto-finalize-websocket)
>
> Example scripts for each endpoint


# Keyterm Prompting
Source: https://docs.cartesia.ai/use-the-api/stt/keyterms

Improve transcription accuracy for specific words and phrases

Keyterm prompting improves transcription accuracy for important terms and phrases by biasing the model toward transcribing them. It’s most useful for important or uncommon words and phrases, such as domain-specific terminology, brand or product names, and rare or invented words.

Pass one or more terms with the `keyterm` query parameter when you open the WebSocket connection:

```text theme={null}
wss://api.cartesia.ai/stt/websocket?model=ink-2&encoding=pcm_s16le&sample_rate=16000&keyterm=Ink%202&keyterm=Cartesia
```

To pass multiple terms, repeat the `keyterm` parameter, one per term:

```text theme={null}
?keyterm=Cartesia&keyterm=Sonic&keyterm=Ink
```

For a multi-word phrase, keep it in a single `keyterm` value and encode spaces as `%20`:

```text theme={null}
?keyterm=Ink%202
```

`keyterms` also works as the parameter name.

How many keyterms you can pass per connection depends on the model:

| Model | Keyterms | Total characters |
| - | - | - |
| `ink-preview` | 500 | 5,000 |
| `ink-2` | 100 | 1,200 |

Exact duplicates are dropped before counting.

> [!NOTE]
>
> Keyterms work on both [Realtime STT (Manual)](/api-reference/stt/websocket) and [Realtime STT (Auto)](/api-reference/stt/turns/websocket). With `ink-2`, you set them when you connect, and they last for the whole connection. With `ink-preview`, you can also [change them mid-stream](#change-keyterms-mid-stream).

> [!TIP]
>
> Connection URLs longer than about 8 KB are rejected with HTTP 414 before the WebSocket opens. A few hundred keyterms can pass that limit, especially non-Latin ones, which grow when URL-encoded. With `ink-preview`, connect with a few keyterms or none, then send the full list in a [`config` message](#change-keyterms-mid-stream) right away.

## SDK usage

The Cartesia [Python](https://pypi.org/project/cartesia/) and [TypeScript/JavaScript](https://www.npmjs.com/package/@cartesia/cartesia-js) SDKs both take a `keyterm` argument on their STT WebSocket clients. Pass a list with one entry per term or phrase. The SDK adds each one to the URL for you.

> [tab] Python
>
> ```python theme={null}
> with client.stt.auto_finalize.websocket(
>     model="ink-2",
>     encoding="pcm_s16le",
>     sample_rate=16000,
>     keyterm=["Cartesia", "Ink 2", "Sonic"],
> ) as connection:
>     ...
> ```
>
> The same `keyterm` argument is available on `client.stt.manual_finalize.websocket(...)` and on the async equivalents (`AsyncCartesia`).

> [tab] TypeScript
>
> ```typescript theme={null}
> const ws = client.stt.autoFinalize.websocket({
>   model: "ink-2",
>   encoding: "pcm_s16le",
>   sampleRate: 16000,
>   keyterm: ["Cartesia", "Ink 2", "Sonic"],
> });
> ```
>
> The same `keyterm` option is available on `client.stt.manualFinalize.websocket(...)`.

## Change keyterms mid-stream

With `ink-preview`, send a `config` message to change keyterms without reconnecting. This works on both realtime endpoints:

```json theme={null}
{ "type": "config", "keyterms": ["Cartesia", "Ink 2", "Sonic"] }
```

* The new list replaces the old one. Send `[]` to clear it, or leave the field out to keep the current list.
* One message can change `keyterms` and `language_hints` together. On Realtime STT (Auto), it can also change [`turn` settings](/use-the-api/stt/turns#configuring-turn-detection), on any model.
* The change takes effect right away, so it also applies to words not returned yet. Those can include speech from just before the message.
* The message is checked against the same limits as at connect time. There's no reply when it works. If anything is wrong, you get an `error` event, nothing changes, and the connection stays open.

If the new list has too many keyterms, you get an error like this:

```json theme={null}
{ "type": "error", "status_code": 400, "title": "Too many keyterms", "message": "At most 500 keyterms are allowed; got 501." }
```

`ink-2` doesn't support changing keyterms mid-stream. It returns an `error` event and keeps the keyterms you connected with.

Send keyterms before the caller starts speaking: in the URL, or in a `config` message right after you connect. If you change them later in the call, a name the model already misheard can still come back the same way.

## Best practices

* Add important or uncommon words and phrases
* Leave out common words such as "the" and "and"
* Keep the list short. Accuracy is strongest when it holds only the terms you expect in this conversation
* Spell each keyterm exactly as it should appear, capitals included


# Languages
Source: https://docs.cartesia.ai/use-the-api/stt/languages

Supported languages, language hints, and language detection

`ink-preview` transcribes [44 languages](#supported-languages) and detects the language automatically, even when a speaker mixes languages in one sentence. If you know which languages to expect, pass them as hints when you connect:

```text theme={null}
wss://api.cartesia.ai/stt/turns/websocket?model=ink-preview&encoding=pcm_s16le&sample_rate=16000&language_hint=hi&language_hint=en
```

Each turn reports the languages detected in the most recent audio, with or without hints. This Hindi sentence uses the English words "order", "tracking", and "help":

```json theme={null}
{
  "type": "turn.end",
  "transcript": "नमस्ते। हाँ, मुझे अपने order की tracking को लेकर थोड़ी help चाहिए थी।",
  "languages": [
    { "language": "hi", "confidence": 1.0 },
    { "language": "en", "confidence": 0.643 }
  ]
}
```

> [!NOTE]
>
> `ink-2` supports English, French, Hindi, Japanese, and Spanish, and detects them automatically. Language hints and detected languages are available on `ink-preview` only.

## Supported languages

Use these codes for language hints. Detected languages use the same codes.

| Language | Code | Language | Code |
| - | - | - | - |
| Arabic | `ar` | Malay | `ms` |
| Bengali | `bn` | Malayalam | `ml` |
| Bulgarian | `bg` | Mandarin | `zh` |
| Cantonese | `yue` | Marathi | `mr` |
| Czech | `cs` | Norwegian | `no` |
| Danish | `da` | Odia | `or` |
| Dutch | `nl` | Polish | `pl` |
| English | `en` | Portuguese | `pt` |
| Finnish | `fi` | Punjabi | `pa` |
| French | `fr` | Romanian | `ro` |
| Georgian | `ka` | Russian | `ru` |
| German | `de` | Slovak | `sk` |
| Greek | `el` | Spanish | `es` |
| Gujarati | `gu` | Swedish | `sv` |
| Hebrew | `he` | Tagalog | `tl` |
| Hindi | `hi` | Tamil | `ta` |
| Hungarian | `hu` | Telugu | `te` |
| Indonesian | `id` | Thai | `th` |
| Italian | `it` | Turkish | `tr` |
| Japanese | `ja` | Ukrainian | `uk` |
| Kannada | `kn` | Urdu | `ur` |
| Korean | `ko` | Vietnamese | `vi` |

## Language hints

Language hints bias the model toward the languages you expect. The model can still transcribe other languages, and without hints it detects the language automatically.

When you know which languages to expect, we highly recommend passing hints. They can improve transcription accuracy, especially on short phrases.

* Pass one `language_hint` query parameter per language, up to 6. In the URL, `language_hints` also works. In a `config` message, use `language_hints`. A `language_hint` field there is ignored.
* Use the base codes from the table above, such as `pt`, not regional codes such as `pt-BR`.
* If you connect with an unsupported code or more than 6 hints, you get an `error` event and the connection closes.
* `ink-2` doesn't take hints. It returns an `error` event if you pass them.
* With `ink-2` and `ink-preview` on Realtime STT (Manual), leave out the `language` query parameter. Only `ink-whisper` uses it. If you pass it anyway, the value must be a language `ink-whisper` supports.

### Change hints mid-stream

With `ink-preview`, send a `config` message to replace the hints without reconnecting. This works on both realtime endpoints:

```json theme={null}
{ "type": "config", "language_hints": ["es", "en"] }
```

* The new list replaces the old one. Send `[]` to clear it, or leave the field out to keep the current list.
* One message can change `keyterms` and `language_hints` together. On Realtime STT (Auto), it can also change [`turn` settings](/use-the-api/stt/turns#configuring-turn-detection), on any model.
* The change takes effect right away, so it also applies to words not returned yet. Those can include speech from just before the message.
* The message is checked against the same limits as at connect time. There's no reply when it works. If anything is wrong, you get an `error` event, nothing changes, and the connection stays open.

To change keyterms mid-stream, see [Keyterm prompting](/use-the-api/stt/keyterms#change-keyterms-mid-stream).

## Detected languages

On [Realtime STT (Auto)](/api-reference/stt/turns/websocket), `turn.eager_end` and `turn.end` include a `languages` list: the languages detected in the most recent audio.

| Field | Type | Description |
| - | - | - |
| `language` | string | Language code from the table above |
| `confidence` | number | How confident the model is that this language was spoken, from 0 (not confident) to 1 (very confident) |

The list is sorted by confidence. On short turns, or after the caller switches languages, the top result can be wrong, even with hints. To choose a reply language, consider the current transcript and any preference the caller has expressed.

The field can be missing, such as on `ink-2` or when a turn has too little audio to detect a language, so check for it first:

```python theme={null}
languages = event.get("languages")
top_candidate = languages[0]["language"] if languages else None  # None means unknown
```

The list holds the languages the model is confident about. If it isn't confident about any, it holds only the most likely one. Each language gets its own score, so the scores don't add up to 1. For example, a turn that code-switches across Hindi and English can score high on both.

On [Realtime STT (Manual)](/api-reference/stt/websocket), there are no turn events. Instead, `flush_done` lists languages at each `finalize`, and `done` lists them when the session ends. Both look at recent audio, so they can include speech from before the previous `finalize`. If no audio arrived since the previous `finalize`, the event has no `languages`. Silence counts as audio too, and with no speech the list can name languages nobody spoke.

### Good to know

* `turn.eager_end` reports languages before the turn is over, and `turn.end` reports them again. The two can differ. If you start a reply on `turn.eager_end`, check the language again at `turn.end`, and regenerate the reply if it changed.

* Hints don't limit detection to the hinted languages. A turn hinted `hi` can come back as `en` if the caller spoke English.

## Where to go next

> [card] [Word timestamps](/use-the-api/stt/word-timestamps)
>
> Start and end times for every word

> [card] [Keyterm prompting](/use-the-api/stt/keyterms)
>
> Improve accuracy on names and rare words

> [card] [API reference](/api-reference/stt/turns/websocket)
>
> Every event and field


# Migration Guides
Source: https://docs.cartesia.ai/use-the-api/stt/migrations

The differences between Ink and other models

Each guide below shows how to move from another speech-to-text API to Ink.

Ink has two realtime endpoints:

1. **Realtime STT (Auto)**: your client sends audio, and Ink finalizes transcripts automatically.
2. **Realtime STT (Manual)**: your client sends audio and signals when to finalize transcripts.

Most speech-to-text APIs combine both behaviors. Cartesia separates them to improve model performance.

**Use Realtime STT (Auto)** for most agents. Many use cases need Realtime STT (Manual) instead, for example:

1. Push-to-talk apps
2. Pipelines where you know speech is over and are waiting for the transcript

## Guides

* [**Deepgram Turn-based Audio (Flux)**](/use-the-api/stt/migrate-from-deepgram-flux)
* **Deepgram Live Audio (Nova)**
  * [Realtime STT (Auto)](/use-the-api/stt/migrate-from-deepgram-nova/auto)\
    Ink automatically finalizes transcripts
  * [Realtime STT (Manual)](/use-the-api/stt/migrate-from-deepgram-nova/manual)\
    Your client decides when to finalize transcripts
* **ElevenLabs Realtime Speech to Text**
  * [Realtime STT (Auto)](/use-the-api/stt/migrate-from-elevenlabs-realtime-speech-to-text/auto)\
    Similar to ElevenLabs's `commit_strategy=vad`
  * [Realtime STT (Manual)](/use-the-api/stt/migrate-from-elevenlabs-realtime-speech-to-text/manual)\
    Similar to ElevenLabs's `commit_strategy=manual`
* **OpenAI Realtime Transcription**
  * [Realtime STT (Auto)](/use-the-api/stt/migrate-from-openai-realtime-transcription/auto)\
    Similar to OpenAI's `turn_detection: server_vad`
  * [Realtime STT (Manual)](/use-the-api/stt/migrate-from-openai-realtime-transcription/manual)\
    Similar to OpenAI's `turn_detection: null`
* [**OpenAI Speech to Text**](/use-the-api/stt/migrate-from-openai-speech-to-text)\
  Batch audio transcription


# Realtime STT (Auto)
Source: https://docs.cartesia.ai/use-the-api/stt/troubleshooting/auto

Transcript errors, high latency, and server errors for `/stt/turns/websocket`

Check these causes of transcript errors, high latency, and server errors on Realtime STT (Auto). For other endpoints, see the main [troubleshooting](/use-the-api/stt/troubleshooting/index) page.

## Transcript errors

> [accordion] Are you joining transcripts correctly?
>
> For the final transcript, take the `transcript` field from each `turn.end` event, one per completed turn. **Add a space between turns when you assemble the full transcript.** Turn transcripts don't include separator spaces, so joining them directly runs words together.
>
> ```python theme={null}
> import json
>
> full_audio_transcript = ""
> turns: list[str] = []
> async for message in websocket:
>     event = json.loads(message)
>     if event["type"] == "turn.end" and event["transcript"].strip():
>         # Skip empty turns, and add a space between completed turns.
>         turns.append(event["transcript"])
>         full_audio_transcript = " ".join(turns)
> ```
>
> Within a turn, `transcript` is **cumulative**. Each `turn.update`, `turn.eager_end`, and `turn.end` event already holds the full text of the turn so far. So if you join the transcripts from `turn.update` and `turn.eager_end` events, you repeat parts of the transcript. This is a common source of duplicated text. Treat these events as updates to the turn state, not transcript chunks.
>
> Read only `turn.end` for the final transcript.

> [accordion] Did you drain all events?
>
> When you're done sending audio for a session, send `{"type": "close"}`. The model then flushes any buffered audio and sends the remaining events. Once the model is done, the server closes the socket for you.
>
> The server buffers some audio to improve transcription accuracy. If you don't send the close command, or you stop reading messages early, that buffered audio isn't processed. That's fine if you don't care about the last second of audio.
>
> ```python theme={null}
> await websocket.send(json.dumps({"type": "close"}))
> async for message in websocket:
>     event = json.loads(message)
>     if event["type"] == "turn.end":
>         turns.append(event["transcript"])
>         # do not stop reading from the websocket!
> print("server closed the connection")
> ```

> [accordion] Are you using a supported language?
>
> `ink-2` supports English, French, Hindi, Japanese, and Spanish. `ink-preview` supports [44 languages](/use-the-api/stt/languages). Both detect the language automatically. With `ink-preview`, you can also pass [language hints](/use-the-api/stt/languages#language-hints) to steer it toward the languages you expect.

> [accordion] Did you pass the right language hints?
>
> With `ink-preview`, we recommend passing [language hints](/use-the-api/stt/languages#language-hints) whenever you know which languages to expect. Hints improve accuracy, especially on short or noisy audio and on closely related languages. They also keep the transcript in the right script. Only `ink-preview` takes hints. Other models return an error if you pass them.

> [accordion] Are you using the right sample rate and encoding?
>
> The model decodes your bytes using the `encoding` and `sample_rate` you declared in the connection. If these parameters are wrong, the server **might not return an error**.
>
> To check them, save your audio data and play it back with [ffplay](https://ffmpeg.org/ffplay.html):
>
> ```bash theme={null}
> # encoding=pcm_s16le
> # sample_rate=16000
> # 1 channel (the API expects mono)
> ffplay -f s16le -ar 16000 -ac 1 audio.raw
>
> # general format
> ffplay -f <encoding_without_pcm_prefix> -ar <sample_rate> -ac <num_channels_must_be_one> <file_path>
> ```
>
> If the playback sounds wrong, your `encoding` or `sample_rate` doesn't match the data. The difference is usually obvious. Correct the values until your audio plays back cleanly, then send those same values to the API.
>
> See [Audio Input](/build-with-cartesia/stt/audio-input) for help finding the right parameters.

> [accordion] Do turns end while the user is still talking?
>
> If a turn ends mid-sentence and the rest arrives as a new turn, check `turn_end_timeout_ms`. It counts from the last transcript text, so a low value can end a turn while the user spells out an email or reads out a number. Leave it at the default, 5600.

## High latency

> [accordion] Did you lower the end timeout for latency?
>
> Don't lower `turn_end_timeout_ms` to get faster replies. The timeout counts from the last transcript text, not from when the user stops speaking, so a low value can end a turn while the user is still talking. We highly recommend not setting it below the default, 5600. Lower values can cut users off mid-sentence.
>
> Use `turn.eager_end` instead. It fires as soon as the user is likely done. Start generating a reply when it fires, cancel it if `turn.resume` arrives, and play it when `turn.end` confirms the turn is over. See the [example code](/use-the-api/stt/turns#example-code).

> [accordion] Did you stop sending audio?
>
> The API expects a continuous stream of audio, so send silence (all zeros) while your audio input is muted.
>
> If you stop sending audio, the server waits for more audio chunks to arrive rather than assuming the user is silent. This is normally what you want, because it handles network lag.

> [accordion] Are you using the right endpoint?
>
> Consider switching to [Realtime STT (Manual)](/api-reference/stt/websocket) if you're building a push-to-talk app, where the user holds a button to speak. It also fits when you want to flush the transcript at fixed points, as in certain evals.
>
> Turn detection adds some delay to the final transcript in `turn.end`, on the order of half a second. If your setup allows it, use Realtime STT (Manual) and send `"finalize"` when the user is done speaking. This can cut out the latency that turn detection adds.

## Server errors

> [accordion] Are you chunking audio?
>
> The realtime WebSocket endpoints expect audio to arrive at roughly the rate it's spoken. If you push a large batch of audio into the socket at once, you can overload the server-side buffer. This may show up as an internal server error.
>
> We recommend streaming audio in 80 ms chunks, paced to realtime. On average, send one second of audio per second of wall-clock time. Here's a [JavaScript example](https://github.com/cartesia-ai/cartesia-js/blob/v3.2.0/examples/browser_examples.ts#L29-L66).
>
> To transcribe a complete file in one go, use [Batch STT](/api-reference/stt/transcribe), which takes the whole file in a single request.


# Troubleshooting
Source: https://docs.cartesia.ai/use-the-api/stt/troubleshooting/index

Transcription errors, high latency, server errors

The two realtime endpoints are named for who finalizes each user turn:

* **Realtime STT (Auto)** (`/stt/turns/websocket`): our model finalizes user turns automatically.
* **Realtime STT (Manual)** (`/stt/websocket`): your client finalizes user turns manually.

Select the endpoint you're using for detailed troubleshooting tips:


# Realtime STT (Manual)
Source: https://docs.cartesia.ai/use-the-api/stt/troubleshooting/manual

Transcript errors, high latency, and server errors for `/stt/websocket`

Check these causes of transcript errors, high latency, and server errors on Realtime STT (Manual). For other endpoints, see the main [troubleshooting](/use-the-api/stt/troubleshooting/index) page.

## Transcript errors

> [accordion] Are you joining transcripts correctly?
>
> Each `transcript` event carries a **delta**: only the text since the last final transcript, not the full transcript for the audio. Append the `text` from every event where `is_final` is `true`:
>
> ```python theme={null}
> import json
>
> transcript = ""
> async for message in websocket:
>     event = json.loads(message)
>     if event["type"] == "transcript" and event["is_final"]:
>         # delta, appended exactly as received
>         transcript += event["text"]
> ```
>
> Include every `transcript` event where `is_final` is `true`:
>
> ```json lines theme={null}
> { "type": "transcript", "is_final": false, "text": "Ignore this" }
> { "type": "transcript", "is_final": true, "text": "This is a" }
> { "type": "transcript", "is_final": true, "text": " single sentence." }
> ```
>
> Don't trim `text`:
>
> ```json lines theme={null}
> "Trimming may"
> " join words."
> ```
>
> ```json theme={null}
> "Trimming mayjoin words."
> ```
>
> Don't join `text` with a space in between:
>
> ```json lines theme={null}
> "Insert"
> "ing spaces is not safe"
> ```
>
> ```json theme={null}
> "Insert ing spaces is not safe"
> ```

> [accordion] Did you drain all events?
>
> When you're done sending audio for a session, send `"close"`. The model then flushes any buffered audio and sends the remaining `transcript` events. Once all audio is processed, the server sends `{ "type": "done" }` and then closes the socket for you.
>
> The server buffers some audio to improve transcription accuracy. If you don't send `"close"`, or you stop reading messages early, that buffered audio isn't processed. That's fine if you don't care about the last second of audio.
>
> ```python theme={null}
> await websocket.send("close")
> async for message in websocket:
>     event = json.loads(message)
>     if event["type"] == "transcript" and event["is_final"]:
>         transcript += event["text"]
>     elif event["type"] == "done":
>         print("done! expect the server to close the connection soon with code=1000")
>         # optional: stop reading messages and close the socket yourself
> print("server closed the connection now")
> ```

> [accordion] Are you using a supported language?
>
> `ink-2` supports English, French, Hindi, Japanese, and Spanish. `ink-preview` supports [44 languages](/use-the-api/stt/languages). Both detect the language automatically. With `ink-preview`, you can also pass [language hints](/use-the-api/stt/languages#language-hints) to steer it toward the languages you expect.

> [accordion] Did you pass the right language hints?
>
> With `ink-preview`, we recommend passing [language hints](/use-the-api/stt/languages#language-hints) whenever you know which languages to expect. Hints improve accuracy, especially on short or noisy audio and on closely related languages. They also keep the transcript in the right script. Only `ink-preview` takes hints. Other models return an error if you pass them.

> [accordion] Are you using the right sample rate and encoding?
>
> The model decodes your bytes using the `encoding` and `sample_rate` you declared in the connection. If these parameters are wrong, the server **might not return an error**.
>
> To check them, save your audio data and play it back with [ffplay](https://ffmpeg.org/ffplay.html):
>
> ```bash theme={null}
> # encoding=pcm_s16le
> # sample_rate=16000
> # 1 channel (the API expects mono)
> ffplay -f s16le -ar 16000 -ac 1 audio.raw
>
> # general format
> ffplay -f <encoding_without_pcm_prefix> -ar <sample_rate> -ac <num_channels_must_be_one> <file_path>
> ```
>
> If the playback sounds wrong, your `encoding` or `sample_rate` doesn't match the data. The difference is usually obvious. Correct the values until your audio plays back cleanly, then send those same values to the API.
>
> See [Audio Input](/build-with-cartesia/stt/audio-input) for help finding the right parameters.

> [accordion] Are you finalizing too often?
>
> Send `finalize` only after the user has finished speaking. Finalizing mid-speech produces transcription errors.

## High latency

> [accordion] Are you sending the finalize command?
>
> The `finalize` command triggers transcription. To finalize the turn, send it after your user signals they're done speaking, or after your VAD detects they stopped:
>
> ```python theme={null}
> await websocket.send("finalize")
> ```
>
> Without it, the model falls back to silence-based auto-finalization. That's slower by design, because it waits out a pause to be sure the user is done.
>
> Send `finalize` as many times as you need. Don't confuse it with `close`, which closes the session permanently.
>
> Only send `finalize` at sensible moments in the audio stream. Finalizing mid-speech produces transcription errors.

> [accordion] Are you using the right endpoint?
>
> If you don't know when your user starts and stops speaking, try [Realtime STT (Auto)](/api-reference/stt/turns/websocket). Our model detects turn boundaries and sends the final transcript as soon as your user is done speaking.
>
> Switching from Realtime STT (Manual) to Realtime STT (Auto) improves final transcript latency out of the box. That's because Realtime STT (Manual) holds on to the last transcript chunk of user speech, expecting your client to send `finalize`.
>
> Realtime STT (Auto) expects nothing from your client except audio. It sends the final transcript in a `turn.end` event as soon as it's ready.

> [accordion] Did you stop sending audio?
>
> The API expects a continuous stream of audio, so send silence (all zeros) while your audio input is muted.
>
> If you stop sending audio, the server waits for more audio chunks to arrive rather than assuming the user is silent. This is normally what you want, because it handles network lag.

## Server errors

> [accordion] Are you chunking audio?
>
> The realtime WebSocket endpoints expect audio to arrive at roughly the rate it's spoken. If you push a large batch of audio into the socket at once, you can overload the server-side buffer. This may show up as an internal server error.
>
> We recommend streaming audio in 80 ms chunks, paced to realtime. On average, send one second of audio per second of wall-clock time. Here's a [JavaScript example](https://github.com/cartesia-ai/cartesia-js/blob/v3.2.0/examples/browser_examples.ts#L29-L66).
>
> To transcribe a complete file in one go, use [Batch STT](/api-reference/stt/transcribe), which takes the whole file in a single request.


# Turn Detection
Source: https://docs.cartesia.ai/use-the-api/stt/turns

Detect user turns automatically, no separate VAD required

[Realtime STT (Auto)](/api-reference/stt/turns/websocket) detects user turns for you, so your voice agent doesn't need its own voice activity detector (VAD).

Traditional VAD solutions decide whether someone is speaking from audio energy alone. Our model detects turns semantically: it considers the conversational context and whether the user’s sentence is linguistically complete. It can tell whether the user is hesitating, thinking mid-sentence, or genuinely done speaking.

## Turn lifecycle

```mermaid theme={null}
stateDiagram-v2
    direction LR
    [*] --> Idle
    Idle --> Speaking: turn.start
    Speaking --> EagerEnded: turn.eager_end
    Speaking --> Idle: turn.end
    EagerEnded --> Speaking: turn.resume
    EagerEnded --> Idle: turn.end
```

Between user turns, the session is idle. When the user begins speaking, `turn.start` fires, followed by `turn.update` events as the transcript builds.

### Example: one turn

The user says *"Hi I need to cancel my subscription please."*

```json lines theme={null}
{ "type": "turn.start" }
{ "type": "turn.update",    "transcript": "Hi I" }
{ "type": "turn.update",    "transcript": "Hi I need to" }
{ "type": "turn.eager_end", "transcript": "Hi I need to cancel" }
{ "type": "turn.resume" }
{ "type": "turn.update",    "transcript": "Hi I need to cancel my subscription" }
{ "type": "turn.eager_end", "transcript": "Hi I need to cancel my subscription please." }
{ "type": "turn.end",       "transcript": "Hi I need to cancel my subscription please." }
```

The first `turn.eager_end` fires early, after "cancel," but the user keeps talking, so `turn.resume` follows. The second `turn.eager_end` comes when the user really is done, and `turn.end` confirms it.

### Events

The API emits these events to describe the state of the conversation:

| Event | Fires when | Includes |
| - | - | - |
| `turn.start` | The user begins speaking. | — |
| `turn.update` | Repeatedly, as the model transcribes the user's speech. | `transcript`, `words` |
| `turn.eager_end` | The model predicts the user might be done speaking. | `transcript`, `words`, `languages` |
| `turn.resume` | The user kept speaking after a `turn.eager_end`. Ignore that `turn.eager_end`. | — |
| `turn.end` | The user turn is definitively complete. | `transcript`, `words`, `languages` |

Only `ink-preview` returns `words` and `languages`. `ink-2` events carry `transcript` only. See [Word timestamps](/use-the-api/stt/word-timestamps) and [Languages](/use-the-api/stt/languages).

The lifecycle comes with a few guarantees:

* The first event in every turn is `turn.start`.
* `turn.eager_end` is always followed by `turn.end` or `turn.resume`.
* `turn.resume` only fires after a preceding `turn.eager_end`.
* `turn.end` always closes the turn; the next turn starts with a new `turn.start`.

Interrupt playback as soon as `turn.start` arrives. In rare cases, `turn.end` may arrive with an empty transcript. If agent playback was interrupted mid-speech, you can ask "Did you say something?" Otherwise, keep listening.

Short responses like "Hmm", "Mhm", or "Mm" can signal acknowledgment or hesitation. Avoid asking the user to repeat them. If an action requires confirmation, ask for a clear yes or no.

## Transcript behavior

The `transcript` property is **cumulative within a turn**: it contains the full text transcribed so far in this user turn, not a delta. You do not need to concatenate partial results across events.

All emitted text is **final**: the model never revises text it has already sent. You can use the partial transcript from a `turn.update` the moment it arrives without worrying about it changing.

On `ink-preview`, `words` works the same way, with one difference: a word is added only once the model has heard all of it. So during a turn, `words` can trail `transcript` slightly. See [Word timestamps](/use-the-api/stt/word-timestamps).

## Configuring turn detection

Turn detection is driven by a single signal: at every moment, the model estimates the **likelihood that the user is in an active turn**, as a value from `0` to `1`. Three thresholds on that value decide when to fire `turn.start`, `turn.eager_end`, and `turn.end`.

Turn detection ships with defaults that work well for most voice agents. `ink-2` and `ink-preview` share these defaults. Tune them to optimize your agent’s conversational flow for your use case, balancing latency against how accurately the model detects where each turn starts and ends.

| Parameter | Description | Default | Range |
| - | - | -: | -: |
| `start_threshold` | Likelihood above which the model emits `turn.start`. | `0.8` | `0.5`–`0.9` |
| `eager_end_threshold` | Likelihood below which the model emits `turn.eager_end`, an early signal that the user may be done speaking. | `0.6` | `0.3`–`0.8` |
| `end_threshold` | Likelihood below which the model emits `turn.end`, signaling that the user turn is complete. | `0.3` | `0.05`–`0.5` |
| `end_timeout_ms` | Longest time in milliseconds a turn can go without new transcript text before the model emits `turn.end`, even if the likelihood stays above `end_threshold`. The clock starts at `turn.start` and restarts each time new text arrives. It does not wait for the user to stop speaking. | `5600` | `640`–`11200` |

Each parameter trades latency against accuracy. The table below shows what moving it in either direction does.

| Parameter | Raise it to | Lower it to |
| - | - | - |
| `start_threshold` | Require stronger evidence that the user has started speaking, reducing false starts on background noise but reacting more slowly when the user really does start | Get faster, more responsive interruption handling, at the risk of false starts |
| `eager_end_threshold` | Trigger eager ends sooner. This improves perceived latency, but the user more often keeps talking after one | Make eager ends more conservative, reducing false eager ends and cancellations when users pause mid-thought |
| `end_threshold` | End turns faster, improving latency but increasing the risk of ending too early | Wait for stronger evidence that the user is finished, reducing mid-thought turn endings for hesitant or slow speakers |
| `end_timeout_ms` | Give users more time to pause, think, or spell out details like emails and numbers before the turn is forced to end | Put a hard cap on how long a turn stays open when the model remains uncertain. Low values can end turns while the user is still talking |

> [!WARNING]
>
> **`end_timeout_ms` counts from the last transcript text, not from when the user stops speaking.** The model can go more than a second without new text while the user is still talking, for example while they spell out an email address, read out a number, or say an unfamiliar name. If the timeout runs out then, the turn ends mid-sentence and the rest arrives as a new turn. Before the first word, the clock runs from `turn.start`, so a very low value can also end a turn with an empty transcript right after it starts.
>
> We highly recommend not setting `end_timeout_ms` below the default, 5600. Lower values can cut users off mid-sentence. To lower latency, use `turn.eager_end` instead: start generating a reply when it fires, and cancel it if `turn.resume` arrives. See [Example code](#example-code).

The three thresholds must stay in order: **`start_threshold` > `eager_end_threshold` > `end_threshold`**. In addition to the ranges above, each value is constrained by its neighbors to preserve this ordering, so you cannot set an eager end threshold above the start threshold or an end threshold above the eager end threshold.

Set them when you connect with [query parameters](/api-reference/stt/turns/websocket) (`turn_start_threshold`, `turn_eager_end_threshold`, `turn_end_threshold`, `turn_end_timeout_ms`), or change them mid-stream with a [`config` message](/api-reference/stt/turns/websocket):

```json theme={null}
{ "type": "config", "turn": { "end_timeout_ms": 8000 } }
```

### Common configurations

Below are some example configurations that make useful starting points. Pick the one closest to your use case, then tune individual thresholds from there.

| Profile | `start_threshold` | `eager_end_threshold` | `end_threshold` | `end_timeout_ms` |
| - | -: | -: | -: | -: |
| **Balanced** (default) | `0.8` | `0.6` | `0.3` | `5600` |
| **Responsive** | `0.7` | `0.6` | `0.4` | `5600` |
| **Patient** | `0.8` | `0.3` | `0.1` | `8000` |

* **Balanced** is the default, and a good place to start for many voice agent conversations.
* **Responsive** favors low latency, for fast back-and-forth conversations.
* **Patient** favors accuracy, for callers who pause to think or look up information, or when cutting someone off mid-turn is costly.

## Example code

Handle `turn.start` and `turn.end` for a working agent: interrupt your agent's speech when the user starts speaking, and generate a reply when they finish. To cut latency, also handle `turn.eager_end`. Start generating a reply the moment it fires, then cancel it if `turn.resume` arrives, or play it the instant `turn.end` confirms the user is done.

```python Start and end theme={null}
async for message in websocket:
    event = json.loads(message)
    if event["type"] == "turn.start":
        interrupted = tts.is_playing()
        tts.interrupt()
    elif event["type"] == "turn.end":
        if not event["transcript"].strip():
            if interrupted:
                tts.speak("Did you say something?")
            continue
        reply = llm.generate(event["transcript"])
        tts.speak(reply)
```

```python With eager end theme={null}
pending_reply = None

async for message in websocket:
    event = json.loads(message)
    match event["type"]:
        case "turn.start":
            interrupted = tts.is_playing()
            tts.interrupt()

        case "turn.eager_end":
            if event["transcript"].strip():
                pending_reply = llm.generate_async(event["transcript"])

        case "turn.resume":
            if pending_reply:
                pending_reply.cancel()
                pending_reply = None

        case "turn.end":
            if not event["transcript"].strip():
                if interrupted:
                    tts.speak("Did you say something?")
                continue
            if pending_reply:
                reply = pending_reply
                pending_reply = None
                tts.speak(reply)
            else:
                tts.speak(llm.generate(event["transcript"]))
```

## Edge cases

### No audio vs silence

The API expects a continuous stream of audio, so send silence (all zeros) while your audio input is muted.

If you stop sending audio, the server waits for more audio chunks to arrive rather than assuming the user is silent. This is normally what you want, because it handles network lag.

### Draining events

When you're done sending audio for a session, send `{"type": "close"}`. The model then flushes any buffered audio and sends the remaining events. Once the model is done, the server closes the socket for you.

The server buffers some audio to improve transcription accuracy. If you don't send the close command, or you stop reading messages early, that buffered audio isn't processed. That's fine if you don't care about the last second of audio.

```python theme={null}
await websocket.send(json.dumps({"type": "close"}))
async for message in websocket:
    event = json.loads(message)
    if event["type"] == "turn.end":
        turns.append(event["transcript"])
        # do not stop reading from the websocket!
print("server closed the connection")
```

### Joining transcripts

For the final transcript, take the `transcript` field from each `turn.end` event, one per completed turn. **Add a space between turns when you assemble the full transcript.** Turn transcripts don't include separator spaces, so joining them directly runs words together.

```python theme={null}
import json

full_audio_transcript = ""
turns: list[str] = []
async for message in websocket:
    event = json.loads(message)
    if event["type"] == "turn.end" and event["transcript"].strip():
        # Skip empty turns, and add a space between completed turns.
        turns.append(event["transcript"])
        full_audio_transcript = " ".join(turns)
```

Within a turn, `transcript` is **cumulative**. Each `turn.update`, `turn.eager_end`, and `turn.end` event already holds the full text of the turn so far. So if you join the transcripts from `turn.update` and `turn.eager_end` events, you repeat parts of the transcript. This is a common source of duplicated text. Treat these events as updates to the turn state, not transcript chunks.

Read only `turn.end` for the final transcript.

## Where to go next

> [card] [Try it out online](https://www.cartesia.ai/ink)
>
> See turn detection in action with no sign-up or code required

> [card] [Use the API](/api-reference/stt/turns/websocket)
>
> Start building with our Realtime STT API

> [card] [Use the SDK](/examples/stt-auto-finalize-websocket)
>
> Take a look at some real code


# Word Timestamps
Source: https://docs.cartesia.ai/use-the-api/stt/word-timestamps

Get the start and end time of every word

Word timestamps tell you when each word was spoken, so you can highlight words as they're said, line up captions, redact audio, or measure how quickly your agent responds.

`ink-preview` includes them in every transcript, with nothing to turn on.

## Which models return them

| Model | Word timestamps |
| - | - |
| `ink-preview` | Always, on Realtime STT (Auto) and Realtime STT (Manual) |
| `ink-whisper` | Always on Realtime STT (Manual). On Batch STT, only when you set `timestamp_granularities` to `["word"]` |
| `ink-2` | Not available yet |

## What each word looks like

Each entry in the `words` list has three fields:

| Field | Type | Description |
| - | - | - |
| `word` | string | The word as it appears in the transcript, including any punctuation attached to it |
| `start` | number | When the word starts, in seconds |
| `end` | number | When the word ends, in seconds |

Times are measured from the first audio you send on the connection, not from the start of each turn. They're rounded to the nearest 10 ms.

## Realtime STT (Auto)

`turn.update`, `turn.eager_end`, and `turn.end` carry `words`, just as they carry `transcript`. `turn.update` has the words so far, and `turn.eager_end` and `turn.end` have every word in the turn. Each new turn starts a fresh list.

A word is added once the model has heard all of it, and its entry never changes after that. So while someone is still talking, `words` can trail the transcript slightly. Here, `someone` is in the transcript but not in `words` yet:

```json theme={null}
{ "type": "turn.update", "transcript": "When you call someone", "words": [
    { "word": "When", "start": 1.11, "end": 1.29 },
    { "word": "you", "start": 1.29, "end": 1.41 },
    { "word": "call", "start": 1.41, "end": 1.68 } ] }
```

