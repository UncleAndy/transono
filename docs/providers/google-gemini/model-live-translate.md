> ## AI Agent Context
> - Full documentation index: https://aistudio.google.com/llms.txt
> - Gemini Docs MCP server (consistent live info): https://gemini-api-docs-mcp.dev
> - Coding agent skills & setup guide: https://aistudio.google.com/docs/coding-agents.md
> - Step-by-step agent setup instructions: https://aistudio.google.com/docs/agent-setup-prompt.md

# Gemini 4 Live Translate

Gemini 4 Live Translate (`gemini-4-live-translate`) is a real-time
speech-to-speech translation model on the [Gemini Live API](/docs/live-api). It
translates spoken conversations across more than 70 languages (4,900+ language
pairs) and cuts initial wait time roughly in half compared to Gemini 3.5 Live
Translate, starting in under two seconds.

By default, the model uses instant voice replication to mirror each speaker's
tone, pacing, and pitch. You can instead select a preset voice from the extended
voice library (over 2,000 preset voices) in `speechConfig` for a fixed output
voice across long sessions. Voices created via the Voices API
(`POST /v1beta/voices`) are not supported. Improved speaker echo handling also
helps the model ignore its own translated audio on speakers and wearables.

> **Important:**
> 
> **Live API (WebSocket) and audio-only input:** `gemini-4-live-translate` is only
> available through the [Live API](/docs/live-api) (`BidiGenerateContent` /
> `BidiGenerateContentConstrained` over WebSockets) and accepts **audio input
> only**. Unary `generateContent`, `streamGenerateContent`, and the Interactions
> API are **not supported** and return `400`.

[Try in Google AI Studio](https://aistudio.google.com/live?model=gemini-4-live-translate)

## Documentation {#documentation}

Read the [Live translation](/docs/live-api/live-translate) guide for setup,
voice selection, and configuration details.

## gemini-4-live-translate {#gemini-4-live-translate}

<table>
<thead>
<tr>
<th>

Property

</th>
<th>

Description

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Model code

</th>
<th>

`gemini-4-live-translate`

</th>
</tr>
<tr>
<td>

Supported data types

</td>
<td>

**Inputs**
Audio (speech)

**Output**
Audio (translated speech) and Text (transcript)

</td>
</tr>
<tr>
<td>

Token and session limits[[*]](/docs/tokens)

</td>
<td>

**Input token limit**
16,384

**Output token limit**
32,768

**Maximum session duration**
60 minutes (sends [`GoAway`](/docs/live-api/session-management#goaway-message) ~50 seconds before disconnect)

**Client inactivity timeout**
120 seconds (closes with WebSocket `1008` / HTTP `409 ABORTED`, no `GoAway`; see [Session lifecycle](/docs/live-api/live-translate#session-lifecycle))

</td>
</tr>
<tr>
<td>

Capabilities

</td>
<td>

[**Audio generation**](/docs/speech-generation)

supported

[**Code execution**](/docs/code-execution)

not-supported

[**Context caching**](/docs/caching)

not-supported

[**File search**](/docs/file-search)

not-supported

[**Function calling**](/docs/function-calling)

not-supported

[**`generateContent`**](/api-reference/generate-content)

not-supported

[**Grounding with Google Maps**](/docs/maps-grounding)

not-supported

[**Grounding with Google Search**](/docs/google-search)

not-supported

[**Image generation**](/docs/image-generation)

not-supported

[**Interactions API**](/docs/interactions-overview)

not-supported

[**Live API**](/docs/live-api)

supported

[**Live translation**](/docs/live-api/live-translate)

supported

[**Structured outputs**](/docs/structured-output)

not-supported

[**Thinking**](/docs/thinking)

not-supported

[**URL context**](/docs/url-context)

not-supported

</td>
</tr>
<tr>
<td>

Consumption options

</td>
<td>

[**Batch API**](/docs/batch-api)

not-supported

[**Flex inference**](/docs/flex-inference)

not-supported

[**Priority inference**](/docs/priority-inference)

not-supported

</td>
</tr>
<tr>
<td>

Versions

</td>
<td>

Read the [model version patterns](/docs/models#model-versions) for more
details.

*   Stable: `gemini-4-live-translate`

</td>
</tr>
<tr>
<td>

Latest update

</td>
<td>

December 2026

</td>
</tr>
<tr>
<td>

Pricing

</td>
<td>

See [Pricing](/docs/models/gemini-4-live-translate#pricing) below and
[Rate limits](/docs/rate-limits#gemini-4-live-translate).

</td>
</tr>
</tbody>
</table>

## Pricing {#pricing}

Standard

<table>
<thead>
<tr>
<th>

Feature

</th>
<th>

Free Tier

</th>
<th>

Paid Tier, per 1M tokens in USD

</th>
</tr>
</thead>
<tbody>
<tr>
<th>

Input price

</th>
<th>

Free of charge

</th>
<th>

$3.50 or $0.0053/min* (audio)

</th>
</tr>
<tr>
<td>

Output price

</td>
<td>

Free of charge

</td>
<td>

$21.00 or $0.0315/min* (audio)

</td>
</tr>
<tr>
<td>

Used to improve our products

</td>
<td>

[Yes](/docs/terms)

</td>
<td>

[No](/docs/terms)

</td>
</tr>
</tbody>
</table>

* Billing is based on total input and output audio token
consumption, calculated at a rate of 25 tokens per second of audio, equating to
an effective price of approximately $0.0368 per minute.

## Migrating from Gemini 3.5 Live Translate {#migrating}

Gemini 4 Live Translate is a drop-in upgrade from
[`gemini-3.5-live-translate-preview`](/docs/models/gemini-3.5-live-translate-preview).
Token pricing is unchanged, and Tier 2 and Tier 3 TPM limits increase.

*   **Model string:** Replace `gemini-3.5-live-translate-preview` with
    `gemini-4-live-translate`. No other code changes are required.
*   **Optional extended voice library:** Keep instant voice replication
    (default) or set `speechConfig` with a preset voice name from the extended
    voice library (`GET /v1beta/voices?type=prebuilt`) for a fixed output voice.
    Voices created via the Voices API are not supported. See
    [Choosing a voice for translated audio](/docs/live-api/live-translate#choosing-a-voice).

