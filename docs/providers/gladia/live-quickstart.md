---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://docs.gladia.io/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://docs.gladia.io/llms.txt
> Use this file to discover all available pages before exploring further.

# Streaming speech-to-text quickstart

> Start live transcription with Gladia using the SDK or WebSocket API. Configure audio, receive partial and final transcripts and tune endpointing.

> [!NOTE]
>
> Live transcription supports **`"solaria-1"` only**.

A live session follows a fixed lifecycle: initialize the session, open the WebSocket, send audio, handle transcript events, then complete the session. You can integrate with the SDK or the direct API. Configure encoding, sample rate, bit depth, and channels so they match the audio you send. [Partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) are provisional; final transcripts complete an utterance. Live transcription uses **Solaria-1**.

> [tab] Using our SDKs
>
> The SDK provides methods for starting a live session, sending audio and handling transcript, error and session-ended events. It also manages WebSocket lifecycle functions such as reconnection and buffering. Check the SDK behavior for your integration and handle unrecoverable errors in your application.
>
> ## Install the SDK
>
> ```sh JavaScript theme={"system"}
> npm install @gladiaio/sdk
> ```
>
> ```sh Python theme={"system"}
> # Using pip
> pip install gladiaio-sdk
>
> # Using uv
> uv add gladiaio-sdk
> ```
>
> ```javascript JavaScript theme={"system"}
> import { GladiaClient } from "@gladiaio/sdk";
> ```
>
> ```python Python theme={"system"}
> from gladiaio_sdk import (
>     GladiaClient,
>     LiveV2InitRequest,
>     LiveV2LanguageConfig,
>     LiveV2MessagesConfig,
>     LiveV2WebSocketMessage,
>     LiveV2InitResponse,
>     LiveV2EndedMessage,
> )
> ```
>
> ## Initiate your real-time session
>
> First, call the [`POST /v2/live`](https://docs.gladia.io/api-reference/v2/live/init) endpoint and pass your configuration.
> It's important to correctly define the properties `encoding`, `sample_rate`, `bit_depth` and `channels` as we need them to parse your audio chunks. These values describe the source-audio format you are sending. Each configured value must match the audio being sent. The sample rate in the examples below is one supported configuration, not the only supported value.
>
> ```typescript JavaScript theme={"system"}
> const gladiaClient = new GladiaClient({
>   apiKey: <YOUR_GLADIA_API_KEY>,
> });
>
> const gladiaConfig = {
>   model: "solaria-1",
>   encoding: 'wav/pcm',
>   sample_rate: 16000,
>   bit_depth: 16,
>   channels: 1,
>   language_config: {
>     languages: ["fr"],
>     code_switching: false,
>   },
> };
>
> const liveSession = gladiaClient.liveV2().startSession(gladiaConfig);
> ```
>
> ```python Python theme={"system"}
> # Our Python SDK supports sync/threaded and asyncio versions.
> gladia_client = GladiaClient(api_key="<YOUR_GLADIA_API_KEY>")
>
> # sync/threaded version
> live_client = gladia_client.live_v2()
> # asyncio version
> live_client = gladia_client.live_v2_async()
>
> init_request = LiveV2InitRequest(
>     model="solaria-1",
>     encoding="wav/pcm",
>     sample_rate=16000,
>     bit_depth=16,
>     channels=1,
>     language_config=LiveV2LanguageConfig(languages=["fr"], code_switching=False),
>     messages_config=LiveV2MessagesConfig(receive_partial_transcripts=True),
> )
>
> live_session = live_client.start_session(init_request)
> ```
>
> > [accordion] Why initiate with POST instead of connecting directly to the WebSocket?
> >
> > * **Security**: Generate the WebSocket URL on your backend and keep your API key private. The init call returns a connectable URL and a session `id` that you can safely pass to web, iOS, or Android clients without exposing credentials in the app.
> > * **Lower infrastructure load**: The secure URL is generated on your backend, the client can connect directly to Gladia's WebSocket server without a pass-through on your side, saving your own resources.
> > * **Resilient reconnection and session continuity**: If the WebSocket disconnects (which can happen on unreliable networks), the session created by the init call lets the client reconnect without losing context. Traditional flows that open a socket first typically force a brand‑new session on disconnect, dropping in‑progress state.
>
> ## Connect to the WebSocket
>
> Now that you've initiated the session and have the URL, you can connect to the WebSocket using your preferred language/framework. Here's an example in JavaScript:
>
> ```typescript JavaScript theme={"system"}
> liveSession.on("message", (message) => {
>   // Handle messages from the API
> });
> liveSession.on("started", (message) => {
>   // Handle start session message
> });
> liveSession.on("ended", (message) => {
>   // Handle end session message
> });
> liveSession.on("error", (message) => {
>   // Handle error message
> });
> ```
>
> ```python Python theme={"system"}
> from gladiaio_sdk import (
>     LiveV2WebSocketMessage,
>     LiveV2InitResponse,
>     LiveV2EndedMessage,
> )
>
> @live_session.on("message")
> def on_message(message: LiveV2WebSocketMessage) -> None:
>     # Handle messages from the API
>     pass
>
> @live_session.on("error")
> def on_error(error: Exception) -> None:
>     # Handle error message
>     print(f"Live session error: {error}")
>
> @live_session.once("started")
> def on_started(_response: LiveV2InitResponse):
>     # Handle start session
>     print("Session started. Listening…")
>
> @live_session.once("ended")
> def on_ended(_ended: LiveV2EndedMessage):
>     # Handle end session
>     print("Session ended.")
> ```
>
> ## Send audio chunks
>
> You can now start sending us your audio chunks through the WebSocket:
>
> ```typescript JavaScript theme={"system"}
> liveSession.sendAudio(audioChunk)
> ```
>
> ```python Python theme={"system"}
> live_session.send_audio(audio_chunk)
> ```
>
> > [!NOTE]
> >
> > A single realtime transcription session cannot exceed **3 hours**. For longer events, start a new session before reaching the limit. See [Concurrency and rate limits](https://docs.gladia.io/chapters/limits-and-specifications/concurrency.md) and [Supported files & duration](https://docs.gladia.io/chapters/limits-and-specifications/supported-formats.md) for details.
>
> ## Read messages
>
> During the whole session, we will send various messages through the WebSocket, the callback URL or webhooks. You can specify which kind of messages you want to receive in the initial configuration. See [`messages_config`](https://docs.gladia.io/api-reference/v2/live/init) for WebSocket messages and [`callback_config`](https://docs.gladia.io/api-reference/v2/live/init) for callback messages.
>
> [Partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) are provisional; final transcripts complete an utterance. Events for the same utterance share `data.id`. A newer partial or final replaces the displayed text for that utterance instead of creating a duplicate. Use [`is_final`](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts) to distinguish partial and final events.
>
> Here's an example of how to read a [`transcript`](https://docs.gladia.io/api-reference/v2/live/message/transcript) message received through a WebSocket:
>
> ```javascript JavaScript theme={"system"}
> liveSession.on("message", (message) => {
>   if (message.type === 'transcript' && message.data.is_final) {
>     console.log(`${message.data.id}: ${message.data.utterance.text}`)
> });
> ```
>
> ```python Python theme={"system"}
> @live_session.on("message")
> def on_message(message: LiveV2WebSocketMessage) -> None:
>     if getattr(message, "type", None) == "transcript":
>         data = getattr(message, "data", None)
>         if not data:
>             return
>         is_final = bool(getattr(data, "is_final", False))
>         utterance = getattr(data, "utterance", None)
>         text = getattr(utterance, "text", "") if utterance else ""
>         if is_final and text:
>             print(text.strip())
> ```
>
> > [!NOTE]
> >
> > **Need low-latency partial results?**
> >
> > Enable [partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) by setting `messages_config.receive_partial_transcripts: true`.
> >
> > Use the `is_final` property to distinguish between partial and final transcript messages.
>
> ## Stop the recording
>
> Finalizing an utterance (`is_final: true`) is not the same as ending the live session. Utterance finals arrive while the session is still open; stopping the session ends the WebSocket flow and triggers final session results. A single live session cannot exceed **3 hours**. For concurrency, HTTP 429 behavior, and capacity limits, see [concurrency and rate limits](https://docs.gladia.io/chapters/limits-and-specifications/concurrency.md).
>
> [Async accuracy benchmarks](https://www.gladia.io/competitors/benchmarks) and the [blind comparison tool](https://www.gladia.io/compare-stt-apis) evaluate async accuracy within their documented scope; neither establishes streaming latency. See [pricing](https://www.gladia.io/pricing) for current charges.
>
> Once you're done, send us the `stop_recording` message. We will process remaining audio chunks and start the post-processing phase, in which we put together the final audio file and results with the add-ons you requested.
>
> You'll receive a message at every step of the process in the WebSocket, or in the callback if configured. Once the post-processing is done, the WebSocket is closed with a code 1000.
>
> ```javascript JavaScript theme={"system"}
> liveSession.stopRecording()
> ```
>
> ```python Python theme={"system"}
> live_session.stop_recording()
> ```
>
> ## Get the final results
>
> If you want to get the complete result, you can call the [`GET /v2/live/:id` endpoint](https://docs.gladia.io/api-reference/v2/live/get) with the `id` you received from the initial request.
>
> ```javascript JavaScript theme={"system"}
>   const response = await fetch(`https://api.gladia.io/v2/live/${sessionId}`, {
>     method: 'GET',
>     headers: {
>       'x-gladia-key': '<YOUR_GLADIA_API_KEY>',
>     },
>   });
>   if (!response.ok) {
>     // Look at the error message
>     // It might be a configuration issue
>     console.error(`${response.status}: ${(await response.text()) || response.statusText}`)
>     return;
>   }
>
>   const result = await response.json();
>   console.log(result)
> ```
>
> ```python Python theme={"system"}
> import os
> import requests
>
> session_id = "<SESSION_ID>"
> api_key = os.environ.get("GLADIA_API_KEY") or "<YOUR_GLADIA_API_KEY>"
>
> response = requests.get(
>     f"https://api.gladia.io/v2/live/{session_id}",
>     headers={"x-gladia-key": api_key},
> )
>
> if not response.ok:
>     print(f"{response.status_code}: {response.text or response.reason}")
> else:
>     print(response.json())
> ```
>
> ```bash cURL theme={"system"}
> curl --request GET \
>   --url https://api.gladia.io/v2/live/ID_OF_THE_SESSION \
>   --header 'x-gladia-key: <YOUR_GLADIA_API_KEY>'
> ```

> [tab] Using the API
>
> ## Initiate your real-time session
>
> First, call the [`POST /v2/live`](https://docs.gladia.io/api-reference/v2/live/init) endpoint and pass your configuration.
> It's important to correctly define the properties `encoding`, `sample_rate`, `bit_depth` and `channels` as we need them to parse your audio chunks. These values describe the source-audio format you are sending. Each configured value must match the audio being sent. The sample rate in the examples below is one supported configuration, not the only supported value.
>
> ```javascript JavaScript theme={"system"}
> const response = await fetch("https://api.gladia.io/v2/live", {
>   method: "POST",
>   headers: {
>     "Content-Type": "application/json",
>     "x-gladia-key": "<YOUR_GLADIA_API_KEY>",
>   },
>   body: JSON.stringify({
>     encoding: "wav/pcm",
>     sample_rate: 16000,
>     bit_depth: 16,
>     channels: 1,
>   }),
> });
> if (!response.ok) {
>   // Look at the error message
>   // It might be a configuration issue
>   console.error(
>     `${response.status}: ${(await response.text()) || response.statusText}`
>   );
>   process.exit(response.status);
> }
>
> const { id, url } = await response.json();
> ```
>
> ```bash cURL theme={"system"}
> curl --request POST \
>   --url https://api.gladia.io/v2/live \
>   --header 'Content-Type: application/json' \
>   --header 'x-gladia-key: YOUR_GLADIA_API_KEY' \
>   --data '{
>     "encoding": "wav/pcm",
>     "sample_rate": 16000,
>     "bit_depth": 16,
>     "channels": 1
>     }
>   '
> ```
>
> You'll receive a response with a WebSocket URL to connect to. If you loose connection, you can reconnect to that same URL and resume where you left off. Here's an example of a response:
>
> > [accordion] Why initiate with POST instead of connecting directly to the WebSocket?
> >
> > * **Security**: Generate the WebSocket URL on your backend and keep your API key private. The init call returns a connectable URL and a session `id` that you can safely pass to web, iOS, or Android clients without exposing credentials in the app.
> > * **Lower infrastructure load**: The secure URL is generated on your backend, the client can connect directly to Gladia's WebSocket server without a pass-through on your side, saving your own resources.
> > * **Resilient reconnection and session continuity**: If the WebSocket disconnects (which can happen on unreliable networks), the session created by the init call lets the client reconnect without losing context. Traditional flows that open a socket first typically force a brand‑new session on disconnect, dropping in‑progress state.
>
> ```json theme={"system"}
> {
>   "id": "636c70f6-92c1-4026-a8b6-0dfe3ecf826f",
>   "url": "wss://api.gladia.io/v2/live?token=636c70f6-92c1-4026-a8b6-0dfe3ecf826f"
> }
> ```
>
> ## Connect to the WebSocket
>
> Now that you've initiated the session and have the URL, you can connect to the WebSocket using your preferred language/framework. Here's an example in JavaScript:
>
> ```javascript JavaScript theme={"system"}
> import WebSocket from "ws";
>
> const socket = new WebSocket(url);
>
> socket.addEventListener("open", function () {
>   // Connection is opened. You can start sending audio chunks.
> });
>
> socket.addEventListener("error", function (error) {
>   // An error occurred during the connection.
>   // Check the error to understand why
> });
>
> socket.addEventListener("close", function ({ code, reason }) {
>   // The connection has been closed
>   // If the "code" is equal to 1000, it means we closed intentionally the connection (after the end of the session for example).
>   // Otherwise, you can reconnect to the same url.
> });
>
> socket.addEventListener("message", function (event) {
>   // All the messages we are sending are in JSON format
>   const message = JSON.parse(event.data.toString());
>   console.log(message);
> });
> ```
>
> ## Send audio chunks
>
> You can now start sending us your audio chunks through the WebSocket. You can send them directly as binary, or in JSON by encoding your chunk in base64, like this:
>
> ```javascript JavaScript theme={"system"}
> // as binary
> socket.send(buffer);
>
> // as json
> socket.send(
>   JSON.stringify({
>     type: "audio_chunk",
>     data: {
>       chunk: buffer.toString("base64"),
>     },
>   })
> );
> ```
>
> > [!NOTE]
> >
> > A single realtime transcription session cannot exceed **3 hours**. For longer events, start a new session before reaching the limit. See [Concurrency and rate limits](https://docs.gladia.io/chapters/limits-and-specifications/concurrency.md) and [Supported files & duration](https://docs.gladia.io/chapters/limits-and-specifications/supported-formats.md) for details.
>
> ## Read messages
>
> During the whole session, we will send various messages through the WebSocket, the callback URL or webhooks. You can specify which kind of messages you want to receive in the initial configuration. See [`messages_config`](https://docs.gladia.io/api-reference/v2/live/init) for WebSocket messages and [`callback_config`](https://docs.gladia.io/api-reference/v2/live/init) for callback messages.
>
> [Partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) are provisional; final transcripts complete an utterance. Events for the same utterance share `data.id`. A newer partial or final replaces the displayed text for that utterance instead of creating a duplicate. Use [`is_final`](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts) to distinguish partial and final events.
>
> Here's an example of how to read a [`transcript`](https://docs.gladia.io/api-reference/v2/live/message/transcript) message received through a WebSocket:
>
> ```javascript JavaScript theme={"system"}
> socket.addEventListener("message", function(event) {
>   // All the messages we are sending are in JSON format
>   const message = JSON.parse(event.data.toString());
>   if (message.type === 'transcript' && message.data.is_final) {
>     console.log(`${message.data.id}: ${message.data.utterance.text}`)
>   }
> });
> ```
>
> > [!NOTE]
> >
> > **Need low-latency partial results?**
> >
> > Enable [partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) by setting `messages_config.receive_partial_transcripts: true`.
> >
> > Use the `is_final` property to distinguish between partial and final transcript messages.
>
> ## Sending multiple audio tracks in real-time
>
> If you have multiple audio sources (like different participants in a conversation) that you need to transcribe simultaneously, you can merge these separate audio tracks into a single multi-channel audio stream and send it over one WebSocket connection. Live sessions support up to **8 channels**; set the `channels` value in your [init request](https://docs.gladia.io/api-reference/v2/live/init.md). See [Multiple channels](https://docs.gladia.io/chapters/limits-and-specifications/multiple-channels.md).
>
> ### Merging multiple audio tracks into one multi-channel WebSocket
>
> This approach allows you to consolidate multiple audio tracks from different participants into a single WebSocket connection while maintaining the ability to identify each speaker through their dedicated channel.
>
> Benefits:
>
> * Reduce the number of WebSocket connections from multiple to just one
> * Maintain speaker identity through channel mapping
> * Simplify synchronization of audio streams from multiple participants
> * Reduce network overhead and connection management complexity
>
> #### Creating a multi-channel audio stream
>
> To combine multiple audio tracks into a single multi-channel stream, you need to interleave the audio samples. Here's a TypeScript function that merges multiple audio buffers into a single multi-channel buffer:
>
> ```typescript TypeScript theme={"system"}
> export function interleaveAudio(channelsData: Buffer[], bitDepth = 16): Buffer {
>   const nbChannels = channelsData.length;
>   if (nbChannels === 1) {
>     return channelsData[0];
>   }
>
>   const bytesPerSample = bitDepth / 8;
>   const samplesPerChannel = channelsData[0].byteLength / bytesPerSample;
>   const audio = Buffer.alloc(nbChannels * samplesPerChannel * bytesPerSample);
>
>   for (let i = 0; i < samplesPerChannel; i++) {
>     for (let j = 0; j < nbChannels; j++) {
>       const sample = channelsData[j].subarray(
>         i * bytesPerSample,
>         (i + 1) * bytesPerSample
>       );
>       audio.set(sample, (i * nbChannels + j) * bytesPerSample);
>     }
>   }
>
>   return audio;
> }
> ```
>
> #### Example use case
>
> Consider a scenario with three participants in a room: Sami, Maxime, and Mark. Instead of opening three separate WebSocket connections (one for each participant), you can merge their audio tracks and send them over a single WebSocket:
>
> 1. Collect audio buffers from each participant
> 2. Merge them into a single multi-channel audio stream using the `interleaveAudio` function
> 3. Specify the number of channels in your API configuration (3 in this case)
> 4. Send the combined audio over a single WebSocket
>
> ```typescript TypeScript theme={"system"}
> // Collect audio buffers from each participant
> const samiAudio = getSamiAudioBuffer();
> const maximeAudio = getMaximeAudioBuffer();
> const markAudio = getMarkAudioBuffer();
>
> // Merge into a multi-channel audio
> // Channel ordering: [0]=Sami, [1]=Maxime, [2]=Mark
> const channelsData = [samiAudio, maximeAudio, markAudio];
> const mergedAudio = interleaveAudio(channelsData, 16); // 16-bit depth
>
> // Initialize a single WebSocket session with multi-channel config
> const response = await fetch("https://api.gladia.io/v2/live", {
>   method: "POST",
>   headers: {
>     "Content-Type": "application/json",
>     "x-gladia-key": "<YOUR_GLADIA_API_KEY>",
>   },
>   body: JSON.stringify({
>     encoding: "wav/pcm",
>     sample_rate: 16000,
>     bit_depth: 16,
>     channels: 3, // Specify the number of channels
>   }),
> });
>
> const { url } = await response.json();
> const socket = new WebSocket(url);
>
> // Send the merged audio over a single WebSocket
> socket.addEventListener("open", function () {
>   socket.send(mergedAudio);
> });
> ```
>
> #### Understanding the response
>
> When you send a multi-channel audio stream to Gladia, the channel order is preserved in the transcription results. Each transcription message will include a `channel` field that indicates which audio channel (and thus which participant) the transcription belongs to:
>
> ```json theme={"system"}
> {
>   "type": "transcript",
>   "session_id": "de70f43f-3041-46e0-892c-8e7f53800a22",
>   "created_at": "2025-04-09T08:44:16.471Z",
>   "data": {
>     "id": "00_00000000",
>     "utterance": {
>       "text": "Hello, I'm Sami. I'm the first speaker",
>       "start": 0.188,
>       "end": 2.852,
>       "language": "en",
>       "channel": 0 // This indicates the first channel (Sami)
>     }
>   }
> }
> ```
>
> ```json theme={"system"}
> {
>   "type": "transcript",
>   "session_id": "de70f43f-3041-46e0-892c-8e7f53800a22",
>   "created_at": "2025-04-09T08:44:19.693Z",
>   "data": {
>     "id": "01_00000000",
>     "utterance": {
>       "text": "And this is Maxime, nice to meet you, I am the second speaker.",
>       "start": 3.468,
>       "end": 6.132,
>       "language": "en",
>       "channel": 1 // This indicates the second channel (Maxime)
>     }
>   }
> }
> ```
>
> ```json theme={"system"}
> {
>   "type": "transcript",
>   "session_id": "a587386c-8755-4c67-ad67-d2c304eb8a49",
>   "created_at": "2025-04-09T08:56:16.370Z",
>   "data": {
>     "id": "00_00000002",
>     "utterance": {
>       "text": "And this is Mark",
>       "start": 8.614,
>       "end": 10.574,
>       "language": "en",
>       "channel": 2 // This indicates the third channel (Mark)
>     }
>   }
> }
> ```
>
> The channel numbers directly correspond to the order in which you added the audio tracks to the `channelsData` array:
>
> * Channel 0 → Sami (first in the array)
>
> * Channel 1 → Maxime (second in the array)
>
> * Channel 2 → Mark (third in the array)
>
> > [!WARNING]
> >
> > Remember to keep track of channel assignments in your application to properly
> > attribute transcriptions to the correct participants.
>
> > [!WARNING]
> >
> > As mentioned in the [Multiple
> > channels](https://docs.gladia.io/chapters/limits-and-specifications/multiple-channels.md) section, transcribing
> > a multi-channel audio stream will be billed based on the total duration
> > multiplied by the number of channels.
>
> ## Read messages from multiple tracks
>
> During the whole session, we will send various messages through the WebSocket, the callback URL or webhooks. You can specify which kind of messages you want to receive in the initial configuration. See [`messages_config`](https://docs.gladia.io/api-reference/v2/live/init) for WebSocket messages and [`callback_config`](https://docs.gladia.io/api-reference/v2/live/init) for callback messages.
>
> Partial and final transcripts behave the same as with a single track; see [Partial transcripts](https://docs.gladia.io/chapters/live-stt/features/partial-transcripts.md) for how to handle them.
>
> Here's an example of how to read a [`transcript`](https://docs.gladia.io/api-reference/v2/live/message/transcript) message received through a WebSocket:
>
> ```javascript JavaScript theme={"system"}
> socket.addEventListener("message", function (event) {
>   // All the messages we are sending are in JSON format
>   const message = JSON.parse(event.data.toString());
>   if (message.type === "transcript" && message.data.is_final) {
>     console.log(`${message.data.id}: ${message.data.utterance.text}`);
>   }
> });
> ```
>
> ## Stop the recording
>
> Finalizing an utterance (`is_final: true`) is not the same as ending the live session. Utterance finals arrive while the session is still open; stopping the session ends the WebSocket flow and triggers final session results. A single live session cannot exceed **3 hours**. For concurrency, HTTP 429 behavior, and capacity limits, see [concurrency and rate limits](https://docs.gladia.io/chapters/limits-and-specifications/concurrency.md).
>
> [Async accuracy benchmarks](https://www.gladia.io/competitors/benchmarks) and the [blind comparison tool](https://www.gladia.io/compare-stt-apis) evaluate async accuracy within their documented scope; neither establishes streaming latency. See [pricing](https://www.gladia.io/pricing) for current charges.
>
> Once you're done, send us the `stop_recording` message. We will process remaining audio chunks and start the post-processing phase, in which we put together the final audio file and results with the add-ons you requested.
>
> You'll receive a message at every step of the process in the WebSocket, or in the callback if configured. Once the post-processing is done, the WebSocket is closed with a code 1000.
>
> ```javascript JavaScript theme={"system"}
> socket.send(
>   JSON.stringify({
>     type: "stop_recording",
>   })
> );
> ```
>
> > [!NOTE]
> >
> > Instead of sending the `stop_recording` message, you can also close the WebSocket with the code 1000.
> > We will still do the post-processing in background and send you the messages through the callback you defined.
> >
> > ```javascript JavaScript theme={"system"}
> > socket.close(1000);
> > ```
>
> ## Get the final results
>
> If you want to get the complete result, you can call the [`GET /v2/live/:id` endpoint](https://docs.gladia.io/api-reference/v2/live/get) with the `id` you received from the initial request.
>
> ```javascript JavaScript theme={"system"}
> const response = await fetch(`https://api.gladia.io/v2/live/${id}`, {
>   method: "GET",
>   headers: {
>     "x-gladia-key": "<YOUR_GLADIA_API_KEY>",
>   },
> });
> if (!response.ok) {
>   // Look at the error message
>   // It might be a configuration issue
>   console.error(
>     `${response.status}: ${(await response.text()) || response.statusText}`
>   );
>   return;
> }
>
> const result = await response.json();
> console.log(result);
> ```
>
> ```bash cURL theme={"system"}
> curl --request GET \
>   --url https://api.gladia.io/v2/live/ID_OF_THE_SESSION \
>   --header 'x-gladia-key: YOUR_GLADIA_API_KEY'
> ```

> [!TIP]
>
> Want to know more about a specific feature? Check out our [Features chapter](https://docs.gladia.io/chapters/live-stt/features) for more details.

## Full code sample

You can find complete code samples in our Github repository:

> [card] [Typescript/Javascript](https://github.com/gladiaio/gladia-samples/tree/main/typescript)

> [card] [Python](https://github.com/gladiaio/gladia-samples/tree/main/python)

> [card] [Browser](https://github.com/gladiaio/gladia-samples/tree/main/javascript-browser)


This documentation is built and hosted on [Mintlify](https://mintlify.com), a developer documentation platform.