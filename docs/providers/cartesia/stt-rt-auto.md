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


