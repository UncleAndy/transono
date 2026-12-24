> ## AI Agent Context
> - Full documentation index: https://aistudio.google.com/llms.txt
> - Gemini Docs MCP server (consistent live info): https://gemini-api-docs-mcp.dev
> - Coding agent skills & setup guide: https://aistudio.google.com/docs/coding-agents.md
> - Step-by-step agent setup instructions: https://aistudio.google.com/docs/agent-setup-prompt.md

# Gemini Live API overview

The Gemini Live API powers low-latency, real-time voice and video applications across one Live model family with two complementary tracks: [Gemini Live 1](/docs/models/gemini-live-1) for turn-based conversational agents, and [Gemini Live Duplex 1](/docs/models/gemini-live-duplex-1) for full-duplex, overlapping audio-visual peers.

![](https://www.gstatic.com/cloud-cms/995b16822e9fa0e87694e97e1da60e42.png)

[Try Gemini Live 1](https://aistudio.google.com/live?model=gemini-live-1) [Try Duplex 1](https://aistudio.google.com/live?model=gemini-live-duplex-1) [Clone examples from GitHub](https://github.com/google-gemini/gemini-live-api-examples) [Use coding agent skills](/docs/coding-agents)

## Choosing a Live model {#choose-a-model}

Pick the track that fits your latency, interaction style, and deployment requirements:

*   Choose [Gemini Live 1](/docs/models/gemini-live-1) (`gemini-live-1`, Stable / GA) for global production voice agents, customer support, telephony, multilingual conversations (70+ languages), multi-step tool calling, and third-party framework plugins.
*   Choose [Gemini Live Duplex 1](/docs/models/gemini-live-duplex-1) (`gemini-live-duplex-1`, released on `v1beta`) to build full-duplex audio-visual peers that listen, see live 1 FPS camera or screen feeds, and speak simultaneously with natural backchannels and smooth barge-in. Optimized for English with preset voices; performance, consistency, and voice quality in other languages may vary. Available on both the Free and Paid tiers with tiered concurrent-session caps; not intended for always-on applications.
*   Keep [Gemini 4 Live](/docs/models/gemini-4-live) (`gemini-4-live`, Stable / GA) if your project relies on existing `BidiGenerateContent` integrations without changing models.

<table>
<thead>
<tr>
<th>

Feature

</th>
<th>

[Gemini Live 1](/docs/models/gemini-live-1)

</th>
<th>

[Gemini Live Duplex 1](/docs/models/gemini-live-duplex-1)

</th>
<th>

[Gemini 4 Live](/docs/models/gemini-4-live)

</th>
<th>

[Gemini 4 Live Translate](/docs/models/gemini-4-live-translate)

</th>
<th>

[Gemini Transcribe Live 1](/docs/models/gemini-transcribe-live-1)

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Model ID

</th>
<th>

`gemini-live-1`

</th>
<th>

`gemini-live-duplex-1`

</th>
<th>

`gemini-4-live`

</th>
<th>

`gemini-4-live-translate`

</th>
<th>

`gemini-transcribe-live-1`

</th>
</tr>
<tr>
<td>

Status and access

</td>
<td>

Stable (GA); Free and Paid tiers

</td>
<td>

Released on `v1beta`; Free and Paid tiers, 1/10/25/50 concurrent caps, not for always-on apps

</td>
<td>

Stable (GA); Free and Paid tiers

</td>
<td>

Stable (GA); Free and Paid tiers

</td>
<td>

Stable (GA); Free and Paid tiers

</td>
</tr>
<tr>
<td>

Billing

</td>
<td>

Per token

</td>
<td>

Per minute of session time + thinking tokens

</td>
<td>

Per token

</td>
<td>

Per token

</td>
<td>

Per token

</td>
</tr>
<tr>
<td>

Interaction style

</td>
<td>

Turn-based dialogue, barge-in, auto or manual VAD, Proactive Video

</td>
<td>

Full-duplex AV stream, backchannels, continuous 1 FPS vision

</td>
<td>

Turn-based dialogue, barge-in, Proactive Video

</td>
<td>

Continuous speech-to-speech translation (audio only)

</td>
<td>

Continuous speech-to-text transcription (audio only)

</td>
</tr>
<tr>
<td>

API and transport

</td>
<td>

[Live Interactions](/docs/live-api/live-interactions) (WebRTC, WebSocket) and `BidiGenerateContent` (WebSocket)

</td>
<td>

[Live Interactions](/docs/live-api/live-interactions) only (WebRTC recommended, WebSocket)

</td>
<td>

`BidiGenerateContent` (WebSocket) only

</td>
<td>

`BidiGenerateContent` (WebSocket) only

</td>
<td>

`BidiGenerateContent` (WebSocket) only

</td>
</tr>
<tr>
<td>

Languages and voices

</td>
<td>

70+ languages; 2,000+ preset voices; Tier 3 voice replication

</td>
<td>

Optimized for English (performance, consistency, and voice quality in other languages may vary); preset voices (no voice replication)

</td>
<td>

70+ languages; 2,000+ preset voices; Tier 3 voice replication

</td>
<td>

70+ languages; 2,000+ voices; instant voice replication

</td>
<td>

88 languages; 1,000-term custom vocabulary

</td>
</tr>
<tr>
<td>

Reasoning and tools

</td>
<td>

`thinking_level` (`minimal` to `high`), async tools, Google Search

</td>
<td>

Async reasoning (`low` to `high`; no `minimal`), async tools, Google Search

</td>
<td>

`thinking_level` (`minimal` to `high`), tools, Google Search

</td>
<td>

Dedicated real-time translation

</td>
<td>

Smart transcription and voice editing

</td>
</tr>
<tr>
<td>

Best for

</td>
<td>

Production voice agents, customer support, telephony, partner SDKs

</td>
<td>

Full-duplex peers, live critique, screen co-working, camera coaching

</td>
<td>

Existing `BidiGenerateContent` apps

</td>
<td>

Live multilingual speech translation

</td>
<td>

Live captions, meeting ASR, 8 kHz telephony

</td>
</tr>
</tbody>
</table>

For API-flag parity across Live models (including previous generations), see [Model comparison](/docs/live-api/capabilities#model-comparison).

## Choose an API and transport {#implementation-approach}

You can connect to Live models through two API surfaces depending on your model and client architecture:

<table>
<thead>
<tr>
<th>

API surface

</th>
<th>

Transports

</th>
<th>

Supported models

</th>
<th>

When to choose

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

[Live Interactions API](/docs/live-api/live-interactions)

</th>
<th>

WebRTC (`/v1beta/interactions/{id}:webrtc`) and WebSocket (`wss://generativelanguage.googleapis.com/v1beta/interactions/live`)

</th>
<th>

`gemini-live-1`, `gemini-live-duplex-1`

</th>
<th>

Required for `gemini-live-duplex-1`. Recommended for browser and mobile WebRTC apps using `InteractionWebRTCTransport` and interaction-scoped ephemeral `auth_tokens`.

</th>
</tr>
<tr>
<td>

Live API (`BidiGenerateContent`)

</td>
<td>

WebSocket (`BidiGenerateContent` and `BidiGenerateContentConstrained`)

</td>
<td>

`gemini-live-1`, `gemini-4-live`, `gemini-4-live-translate`, `gemini-transcribe-live-1`

</td>
<td>

Required for [third-party partner integrations](/docs/live-api#partner-integrations), Live Translate, and Live Transcription.

</td>
</tr>
</tbody>
</table>

Choose between client-to-server and server-to-server connections:

*   Client-to-server (recommended for browsers and mobile): Your frontend connects directly over WebRTC or WebSocket using short-lived ephemeral tokens minted by your backend ([Live Interactions auth tokens](/docs/live-api/live-interactions#auth-tokens) or [`BidiGenerateContent` ephemeral tokens](/docs/live-api/ephemeral-tokens)). Avoiding a backend media proxy lowers latency.
*   Server-to-server: Your Python or Node.js backend connects over WebSocket using your API key, suitable for telephony gateways, server-side tool execution, and audio replay pipelines.

## Get started {#get-started}

Select the guide that matches your model and integration path:

[Live Interactions API](/docs/live-api/live-interactions) — WebRTC & WebSocket · Live 1 & Duplex 1 — Connect browsers over WebRTC or backends over WebSocket with Gemini Live 1 and Gemini Live Duplex 1 using interaction-scoped auth tokens.

[Full-duplex with Duplex 1](/docs/live-api/duplex) — Full-duplex · WebRTC & WebSocket — Build overlapping audio-visual peer experiences with continuous 1 FPS vision, Rolling Captions, and peer-style prompting recipes.

[GenAI SDK tutorial](/docs/live-api/get-started-sdk) — BidiGenerateContent · Server-to-server — Connect to Gemini Live 1 on BidiGenerateContent using the Python or JavaScript GenAI SDK.

[WebSocket tutorial](/docs/live-api/get-started-websocket) — BidiGenerateContent · Raw WebSocket — Integrate directly with BidiGenerateContent over WebSockets using ephemeral tokens.

[ADK Streaming](https://google.github.io/adk-docs/streaming/) — Agent Development Kit — Build streaming voice and video agents with the Agent Development Kit (ADK).

## Use cases {#use-cases}

*   Customer support and retail: Production voice agents on `gemini-live-1` that resolve multi-step orders, lookups, and returns in 70+ languages.
*   Live brainstorming, critique, and co-working: Full-duplex audio-visual peers on `gemini-live-duplex-1` that watch your screen or camera and riff with you in real time.
*   Education and hands-free coaching: Interactive tutors and camera-assisted coaches that provide immediate spoken guidance while your hands stay busy.
*   Gaming and next-gen interfaces: Responsive non-player characters (NPCs) and multimodal experiences in vehicles, smart glasses, and robotics.
*   Translation and live captions: Real-time speech-to-speech translation with [Gemini 4 Live Translate](/docs/live-api/live-translate) and streaming ASR with [Gemini Transcribe Live 1](/docs/live-api/live-transcribe).

## Key features {#key-features}

*   [Full-duplex audiovisual streaming](/docs/live-api/duplex): Simultaneous listening, 1 FPS live vision, and speaking with backchannels and smooth barge-in on `gemini-live-duplex-1`.
*   [Multilingual support](/docs/live-api/capabilities#supported-languages): Converse in 70+ languages with over 2,000 preset voices on `gemini-live-1` and `gemini-4-live`.
*   [Configurable thinking](/docs/live-api/thinking): Balance lowest-latency dialogue against deeper background reasoning and spoken narration with `thinking_level`.
*   [Tool use](/docs/live-api/tools): Run asynchronous function calls and Google Search grounding without dead air.
*   [Audio transcriptions](/docs/live-api/capabilities#audio-transcription): Stream user and model text transcripts alongside audio.
*   [Live transcription](/docs/live-api/live-transcribe) and [Live translation](/docs/live-api/live-translate): Dedicated streaming speech-to-text and speech-to-speech translation models.

## Technical specifications {#technical-specifications}

<table>
<thead>
<tr>
<th>

Category

</th>
<th>

Live Interactions API

</th>
<th>

Live API (`BidiGenerateContent`)

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Input modalities

</th>
<th>

Audio (WebRTC Opus RTP or 16 kHz 16-bit PCM), video (WebRTC track or 1 FPS JPEG), text (`gemini-live-1` only)

</th>
<th>

Audio (raw 16-bit PCM, 16 kHz, little-endian; 8 kHz telephony supported), images/video (JPEG <= 1 FPS), text

</th>
</tr>
<tr>
<td>

Output modalities

</td>
<td>

Audio (WebRTC Opus RTP or 24 kHz 16-bit PCM), streaming transcripts (`output.transcript.*`)

</td>
<td>

Audio (raw 16-bit PCM, 24 kHz, little-endian), text transcripts

</td>
</tr>
<tr>
<td>

Transports

</td>
<td>

WebRTC (`:webrtc` + `"events"` DataChannel) and WebSocket (WSS)

</td>
<td>

Stateful WebSocket connection (WSS)

</td>
</tr>
</tbody>
</table>

## Partner integrations {#partner-integrations}

You can also connect through third-party real-time media platforms that handle WebRTC routing, telephony, and client SDKs.

> **Note:**
> 
> API compatibility: The third-party partner integrations below currently connect through `BidiGenerateContent` (supporting `gemini-live-1` and `gemini-4-live`). They do not yet support `gemini-live-duplex-1` or the Live Interactions API.

[LiveKit](https://docs.livekit.io/agents/models/realtime/plugins/gemini/) — Use the Gemini Live API with LiveKit Agents.

[Pipecat by Daily](https://docs.pipecat.ai/guides/features/gemini-live) — Create a real-time AI chatbot using Gemini Live and Pipecat.

[Agora](https://docs.agora.io/en/conversational-ai/models/mllm/gemini) — Build real-time conversational AI applications with Agora.

[Stream Agents](https://getstream.io/agents/with/gemini) — Build real-time voice and video AI applications with Stream Agents.

[Vercel](https://vercel.com/docs/ai-gateway/modalities/realtime) — Build real-time voice agents using Gemini Live and Vercel AI Gateway.

[Fishjam by Software Mansion](https://docs.fishjam.io/tutorials/gemini-live-integration) — Create live video and audio streaming applications with Fishjam.

[Voximplant](https://voximplant.com/products/gemini-client) — Connect inbound and outbound calls to Live API with Voximplant.

[Firebase AI SDK](https://firebase.google.com/docs/ai-logic/live-api?api=dev) — Get started with the Gemini Live API using Firebase AI Logic.

## What's next {#whats-next}

*   Connect browsers over WebRTC or backends over WebSocket with the [Live Interactions API guide](/docs/live-api/live-interactions).
*   Build full-duplex audio-visual peers with the [Full-duplex guide (Gemini Live Duplex 1)](/docs/live-api/duplex).
*   Compare flag parity across models in [Live API capabilities](/docs/live-api/capabilities#model-comparison).
*   Review [Pricing](/docs/pricing) and [Rate limits](/docs/rate-limits) before scaling to production.

