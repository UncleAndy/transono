# WebSocket Basic
Source: https://docs.cartesia.ai/examples/tts-websocket-basic

Basic WebSocket usage: open a connection, stream a transcript on a context, and save the audio.

> [tab] Python
>
> ```python theme={null}
> def tts_websocket_basic(client: Cartesia) -> None:
>     """Basic WebSocket usage with websocket_connect() context manager."""
>     with client.tts.websocket_connect() as ws:
>         ctx = ws.context(
>             model_id="sonic-3.6",
>             voice="6ccbfb76-1fc6-48f7-b71d-91ac6298247b",
>             output_format={"container": "raw", "encoding": "pcm_s16le", "sample_rate": 44100},
>             language="en",
>         )
>         ctx.push("Hello, world!")
>         ctx.no_more_inputs()
>
>         import datetime
>
>         filename = f"tts_websocket_basic_{datetime.datetime.now().strftime('%Y%m%d_%H%M%S')}.pcm"
>
>         # Write chunks to file as they arrive.
>         # You could also send chunks over the network, play them in real-time, etc.
>         with open(filename, "wb") as f:
>             for response in ctx.receive():
>                 if response.type == "chunk" and response.audio:
>                     f.write(response.audio)
>                 elif response.type == "error":
>                     print(f"error: {response.message or response.title}")
>
>         print(f"Saved audio to {filename}")
>         print(f"Play with:\n  $ ffplay -f s16le -ar 44100 {filename}")
> ```
>
> From [cartesia-python/examples/examples.py:198](https://github.com/cartesia-ai/cartesia-python/blob/v4.0.1/examples/examples.py#L198)

> [tab] Python (Async)
>
> ```python theme={null}
> async def tts_websocket_basic_async(client: AsyncCartesia) -> None:
>     """Async WebSocket usage with websocket_connect()."""
>     import datetime
>
>     async with client.tts.websocket_connect() as ws:
>         ctx = ws.context(
>             model_id="sonic-3.6",
>             voice="6ccbfb76-1fc6-48f7-b71d-91ac6298247b",
>             output_format={"container": "raw", "encoding": "pcm_s16le", "sample_rate": 44100},
>             language="en",
>         )
>         await ctx.push("Hello, world!")
>         await ctx.no_more_inputs()
>
>         filename = f"tts_ws_basic_async_{datetime.datetime.now().strftime('%Y%m%d_%H%M%S')}.pcm"
>
>         with open(filename, "wb") as f:
>             async for response in ctx.receive():
>                 if response.type == "chunk" and response.audio:
>                     f.write(response.audio)
>                 elif response.type == "error":
>                     print(f"error: {response.message or response.title}")
>
>         print(f"Saved audio to {filename}")
>         print(f"Play with: ffplay -f s16le -ar 44100 {filename}")
> ```
>
> From [cartesia-python/examples/async_examples.py:123](https://github.com/cartesia-ai/cartesia-python/blob/v4.0.1/examples/async_examples.py#L123)

> [tab] TypeScript
>
> ```typescript theme={null}
> async function ttsWebsocketBasic(client: Cartesia): Promise<void> {
>   const ws = await client.tts.websocket();
>   ws.on('error', (err) => console.error('WS error:', err.message));
>
>   const filename = `tts_websocket_basic_${timestamp()}.pcm`;
>   const file = fs.createWriteStream(filename);
>
>   try {
>     const ctx = ws.context({
>       model_id: 'sonic-3.6',
>       voice: '6ccbfb76-1fc6-48f7-b71d-91ac6298247b',
>       output_format: { container: 'raw', encoding: 'pcm_f32le', sample_rate: 44100 },
>       language: 'en',
>     });
>
>     await ctx.push({ transcript: 'Hello, world!' });
>     await ctx.no_more_inputs();
>
>     for await (const event of ctx.receive()) {
>       if (event.type === 'chunk') {
>         if (event.audio) file.write(event.audio);
>       } else if (event.type === 'error') {
>         throw new Error(`${event.title}: ${event.message}`);
>       }
>     }
>
>     console.log(`Saved audio to ${filename}`);
>     console.log(`Play with:\n  $ ffplay -f f32le -ar 44100 ${filename}`);
>   } finally {
>     file.end();
>     ws.close();
>   }
> }
> ```
>
> From [cartesia-js/examples/node_examples.ts:131](https://github.com/cartesia-ai/cartesia-js/blob/v4.0.1/examples/node_examples.ts#L131)

## Run this example

> [tab] Python
>
> ```sh theme={null}
> git clone --branch v4.0.1 https://github.com/cartesia-ai/cartesia-python
> cd cartesia-python
> uv sync
> CARTESIA_API_KEY=YOUR_KEY uv run examples/examples.py tts_websocket_basic
> ```

> [tab] Python (Async)
>
> ```sh theme={null}
> git clone --branch v4.0.1 https://github.com/cartesia-ai/cartesia-python
> cd cartesia-python
> uv sync
> CARTESIA_API_KEY=YOUR_KEY uv run examples/async_examples.py tts_websocket_basic_async
> ```

> [tab] TypeScript
>
> ```sh theme={null}
> git clone --branch v4.0.1 https://github.com/cartesia-ai/cartesia-js
> cd cartesia-js
> pnpm i
> CARTESIA_API_KEY=YOUR_KEY pnpm tsn examples/node_examples.ts ttsWebsocketBasic
> ```


# WebSocket Concurrent Contexts
