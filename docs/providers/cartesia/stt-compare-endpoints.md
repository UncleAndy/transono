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


