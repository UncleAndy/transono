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


