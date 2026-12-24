# Realtime conversations

> For the complete documentation index, see [llms.txt](/llms.txt). Markdown versions of documentation pages are available by appending `.md` to the page URL.

Once you have connected to the Realtime API through either [WebRTC](https://developers.openai.com/api/docs/guides/voice-webrtc.md?api=realtime) or [WebSocket](https://developers.openai.com/api/docs/guides/voice-websockets.md?api=realtime), you can call a Realtime model (such as [`gpt-realtime-2.1`](https://developers.openai.com/api/docs/models/gpt-realtime-2.1)) to have speech-to-speech conversations. Doing so will require you to **send client events** to initiate actions, and **listen for server events** to respond to actions taken by the Realtime API.

This guide will walk through the event flows required to use model capabilities like audio and text generation, image input, and function calling, and how to think about the state of a Realtime Session.

If you do not need to have a conversation with the model, meaning you don't
  expect any response, you can use the Realtime API in [transcription
  mode](https://developers.openai.com/api/docs/guides/realtime-transcription.md).

## Realtime speech-to-speech sessions

A Realtime Session is a stateful interaction between the model and a connected client. The key components of the session are:

- The **Session** object, which controls the parameters of the interaction, like the model being used, the voice used to generate output, and other configuration.
- A **Conversation**, which represents user input Items and model output Items generated during the current session.
- **Responses**, which are model-generated audio or text Items that are added to the Conversation.

**Input audio buffer and WebSockets**

If you are using WebRTC, much of the media handling required to send and receive audio from the model is assisted by WebRTC APIs.



If you are using WebSockets for audio, you will need to manually interact with the **input audio buffer** by sending audio to the server, sent with JSON events with base64-encoded audio.

All these components together make up a Realtime Session. You will use client events to update the state of the session, and listen for server events to react to state changes within the session.

![diagram realtime state](https://openaidevs.retool.com/api/file/11fe71d2-611e-4a26-a587-881719a90e56)

## Session lifecycle events

After initiating a session via either [WebRTC](https://developers.openai.com/api/docs/guides/voice-webrtc.md?api=realtime) or [WebSockets](https://developers.openai.com/api/docs/guides/voice-websockets.md?api=realtime), the server will send a [`session.created`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.created) event indicating the session is ready. On the client, you can update the current session configuration with the [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) event. Most session properties can be updated at any time, except for the `voice` the model uses for audio output, after the model has responded with audio once during the session. The maximum duration of a Realtime session is **60 minutes**.

Send a `session.update` event with `session.type` set to `realtime` and the new instructions in `session.instructions`. You can send this event over your existing WebRTC data channel or WebSocket. For a running WebRTC call, the [server-side WebSocket example](https://developers.openai.com/api/docs/guides/voice-server-controls.md?api=realtime#with-webrtc) sends the update and waits for the matching response.

<details>
<summary>Identify a saved prompt in an older session update</summary>

These historical examples include `session.prompt`. Remove that field, substitute any variables in your application, and pass the resulting instructions and session settings directly. See [Migrate from prompt objects](https://developers.openai.com/api/docs/guides/prompting/migrate-from-prompt-object.md).

Legacy session update with a saved prompt ID

```typescript
const event = {
  type: "session.update",
  session: {
    type: "realtime",
    model: "gpt-realtime-2.1",
    // Lock the output to audio (set to ["text"] if you want text without audio)
    output_modalities: ["audio"],
    audio: {
      input: {
        format: {
          type: "audio/pcm",
          rate: 24000,
        },
        turn_detection: {
          type: "semantic_vad",
        },
      },
      output: {
        format: {
          type: "audio/pcm",
          rate: 24000,
        },
        voice: "marin",
      },
    },
    // Use a server-stored prompt by ID. Optionally pin a version and pass variables.
    prompt: {
      id: "pmpt_123", // your stored prompt ID
      version: "89", // optional: pin a specific version
      variables: {
        city: "Paris", // example variable used by your prompt
      },
    },
    // You can still set direct session fields; these override prompt fields if they overlap:
    instructions:
      "Speak clearly and briefly. Confirm understanding before taking actions.",
  },
};

// WebRTC data channel and WebSocket both have .send()
dataChannel.send(JSON.stringify(event));
```

```python
event = {
    "type": "session.update",
    "session": {
        "type": "realtime",
        "model": "gpt-realtime-2.1",
        # Choose ["audio"] or ["text"]; do not combine them.
        "output_modalities": ["audio"],
        "audio": {
            "input": {
                "format": {
                    "type": "audio/pcm",
                    "rate": 24000,
                },
                "turn_detection": {"type": "semantic_vad"},
            },
            "output": {
                "format": {
                    "type": "audio/pcmu",
                },
                "voice": "marin",
            },
        },
        # Use a server-stored prompt by ID. Optionally pin a version and pass variables.
        "prompt": {
            "id": "pmpt_123",  # Your stored prompt ID.
            "version": "89",  # Optional: pin a specific version.
            "variables": {
                "city": "Paris",  # Example variable used by your prompt.
            },
        },
        # Direct session fields override prompt fields if they overlap.
        "instructions": "Speak clearly and briefly. Confirm understanding before taking actions.",
    },
}
ws.send(json.dumps(event))
```

```go
// Replace pmpt_123 and 89 with an existing saved prompt and version.
// The saved prompt must define the city variable.
if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfSessionUpdate(realtime.RealtimeSessionCreateRequestParam{
	Model: "gpt-realtime-2.1",
	Prompt: responses.ResponsePromptParam{
		ID:      "pmpt_123",
		Version: openai.String("89"),
		Variables: map[string]responses.ResponsePromptVariableUnionParam{
			"city": {
				OfString: openai.String("Paris"),
			},
		},
	},
	OutputModalities: []string{"audio"},
	Instructions:     openai.String("Speak clearly and briefly. Confirm before taking action."),
	Audio: realtime.RealtimeAudioConfigParam{
		Input: realtime.RealtimeAudioConfigInputParam{
			Format: realtime.RealtimeAudioFormatsUnionParam{
				OfAudioPCM: &realtime.RealtimeAudioFormatsAudioPCMParam{
					Rate: 24000,
				},
			},
			TurnDetection: realtime.RealtimeAudioInputTurnDetectionUnionParam{
				OfSemanticVad: &realtime.RealtimeAudioInputTurnDetectionSemanticVadParam{},
			},
		},
		Output: realtime.RealtimeAudioConfigOutputParam{
			Format: realtime.RealtimeAudioFormatsUnionParam{
				OfAudioPCM: &realtime.RealtimeAudioFormatsAudioPCMParam{
					Rate: 24000,
				},
			},
			Voice: realtime.RealtimeAudioConfigOutputVoiceUnionParam{
				OfString: openai.String("marin"),
			},
		},
	},
})); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonValue;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

// Replace pmpt_123 with your stored prompt ID.
var pcm =
    RealtimeAudioFormats.AudioPcm.builder()
        .type(RealtimeAudioFormats.AudioPcm.Type.AUDIO_PCM)
        .rate(RealtimeAudioFormats.AudioPcm.Rate._24000)
        .build();
connection.send(
    RealtimeClientEvent.ofSessionUpdate(
        SessionUpdateEvent.builder()
            .session(
                RealtimeSessionCreateRequest.builder()
                    .model("gpt-realtime-2.1")
                    .addOutputModality(RealtimeSessionCreateRequest.OutputModality.AUDIO)
                    .audio(
                        RealtimeAudioConfig.builder()
                            .input(
                                RealtimeAudioConfigInput.builder()
                                    .format(pcm)
                                    .turnDetection(
                                        RealtimeAudioInputTurnDetection.SemanticVad.builder()
                                            .build())
                                    .build())
                            .output(
                                RealtimeAudioConfigOutput.builder()
                                    .format(pcm)
                                    .voice("marin")
                                    .build())
                            .build())
                    .prompt(
                        com.openai.models.responses.ResponsePrompt.builder()
                            .id("pmpt_123")
                            .version("89")
                            .variables(
                                com.openai.models.responses.ResponsePrompt.Variables.builder()
                                    .putAdditionalProperty("city", JsonValue.from("Paris"))
                                    .build())
                            .build())
                    .instructions(
                        "Speak clearly and briefly. Confirm understanding before taking actions.")
                    .build())
            .build()));
```

```ruby
# Replace the illustrative IDs and URLs below with your own resource values.
connection.session.update(
  type: :realtime,
  model: "gpt-realtime-2.1",
  output_modalities: [:audio],
  audio: {
    input: {
      format: {
        type: :"audio/pcm",
        rate: 24_000
      },
      turn_detection: { type: :semantic_vad }
    },
    output: {
      format: {
        type: :"audio/pcm",
        rate: 24_000
      },
      voice: :marin
    }
  },
  prompt: {
    id: "pmpt_123",
    version: "89",
    variables: { city: "Paris" }
  },
  instructions: "Speak clearly and briefly. Confirm before taking action."
)
```

</details>

When the session has been updated, the server will emit a [`session.updated`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.updated) event with the new state of the session.

<table>
  <tr>
    <th>Related client events</th>
    <th>Related server events</th>
  </tr>
  <tr>
    <td>
      [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update)
    </td>
    <td>
      [`session.created`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.created)
      

      [`session.updated`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.updated)
    </td>
  </tr>
</table>

## Text inputs and outputs

To generate text with a Realtime model, add text input to the conversation, request a response, and listen for server events. For text-only output, set `output_modalities` to `["text"]` in [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) for the session or [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) for one response.

Create a new text conversation item using the [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create) client event. This is similar to sending a [user message (prompt) in Chat Completions](https://developers.openai.com/api/docs/guides/text.md) in the REST API.

Create a conversation item with user input

```typescript
const event = {
  type: "conversation.item.create",
  item: {
    type: "message",
    role: "user",
    content: [
      {
        type: "input_text",
        text: "What Prince album sold the most copies?",
      },
    ],
  },
};

// WebRTC data channel and WebSocket both have .send()
ws.send(JSON.stringify(event));
```

```python
event = {
    "type": "conversation.item.create",
    "item": {
        "type": "message",
        "role": "user",
        "content": [
            {
                "type": "input_text",
                "text": "What Prince album sold the most copies?",
            }
        ],
    },
}
ws.send(json.dumps(event))
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfConversationItemCreate(realtime.RealtimeConversationItemUserMessageParam{
	Content: []realtime.RealtimeConversationItemUserMessageContentParam{
		{
			Text: openai.String("What Prince album sold the most copies?"),
			Type: "input_text",
		},
	},
})); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonMissing;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

connection.send(
    RealtimeClientEvent.ofConversationItemCreate(
        ConversationItemCreateEvent.builder()
            .item(
                RealtimeConversationItemUserMessage.builder()
                    .object_(JsonMissing.of())
                    .addContent(
                        RealtimeConversationItemUserMessage.Content.builder()
                            .type(RealtimeConversationItemUserMessage.Content.Type.INPUT_TEXT)
                            .text("What Prince album sold the most copies?")
                            .build())
                    .build())
            .build()));
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

RealtimeMessageItem item = RealtimeItem.CreateUserMessageItem("What Prince album sold the most copies?");
item.Id = Guid.NewGuid().ToString("N");
await session.SendCommandAsync(new RealtimeClientCommandConversationItemCreate(item), timeout.Token);
```

```ruby
connection.conversation.items.create(
  type: :message,
  role: :user,
  content: [
    {
      type: :input_text,
      text: "What is the weather like today?"
    }
  ]
)

receipt = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)
  next unless event.is_a?(OpenAI::Realtime::ConversationItemDone)

  event.item.is_a?(OpenAI::Realtime::RealtimeConversationItemUserMessage)
end
raise "Connection closed before the conversation item was acknowledged" unless receipt
```


After adding the user message to the conversation, send the [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) event to initiate a response from the model. Choose one output modality: `audio` produces audio with its transcript, and `text` produces text only. If you'd like to generate text only, you can specify that when sending the `response.create` client event, as shown below.

Generate a text-only response

```typescript
const event = {
  type: "response.create",
  response: {
    output_modalities: ["text"],
  },
};

// WebRTC data channel and WebSocket both have .send()
ws.send(JSON.stringify(event));
```

```python
event = {"type": "response.create", "response": {"output_modalities": ["text"]}}
ws.send(json.dumps(event))
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventUnionParam{
	OfResponseCreate: &realtime.ResponseCreateEventParam{
		Response: realtime.RealtimeResponseCreateParams{
			OutputModalities: []string{"text"},
		},
	},
}); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

connection.send(
    RealtimeClientEvent.ofResponseCreate(
        ResponseCreateEvent.builder()
            .response(
                RealtimeResponseCreateParams.builder()
                    .addOutputModality(RealtimeResponseCreateParams.OutputModality.TEXT)
                    .build())
            .build()));
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

await session.SendCommandAsync(new RealtimeClientCommandResponseCreate
{
    ResponseOptions = new()
    {
        OutputModalities =
        {
            RealtimeOutputModality.Text
        }
    }
}, timeout.Token);
```

```ruby
connection.response.create(
  output_modalities: [:text],
  instructions: "Respond with a concise text message."
)

response_done = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)
  next unless event.is_a?(OpenAI::Realtime::ResponseDoneEvent)

  raise "Response failed: #{event.response.status}" unless event.response.status == :completed

  true
end
raise "Connection closed before the response completed" unless response_done
```


When the response is completely finished, the server will emit the [`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done) event. This event will contain the full text generated by the model, as shown below.

Listen for response.done to see the final results

```typescript
function handleEvent(message: import("ws").RawData | MessageEvent<string>) {
  const data = "data" in message ? message.data : message.toString();
  const serverEvent = JSON.parse(data);
  if (serverEvent.type === "response.done") {
    console.log(serverEvent.response.output[0]);
  }
}

// Listen for server messages (WebRTC)
// dataChannel.addEventListener("message", handleEvent);

// Listen for server messages (WebSocket)
ws.on("message", handleEvent);
```

```python
def on_message(ws, message):
    server_event = json.loads(message)
    if server_event["type"] == "response.done":
        print(server_event["response"]["output"][0])
```

```go
func receiveUntil(ctx context.Context, conn *realtime.RealtimeConnection, terminal string) (realtime.RealtimeServerEventUnion, error) {
	for {
		event, err := conn.Recv(ctx)
		if err != nil {
			return event, fmt.Errorf("waiting for %s: %w", terminal, err)
		}
		if event.Type == "error" {
			return event, fmt.Errorf("Realtime API error: %s", event.OfRealtimeErrorEvent.Error.Message)
		}
		if event.Type == "response.done" && event.OfResponseDoneEvent.Response.Status != "completed" {
			return event, fmt.Errorf("response ended with status %s", event.OfResponseDoneEvent.Response.Status)
		}
		if event.Type == "response.done" {
			response := event.OfResponseDoneEvent.Response
			fmt.Println("Response status:", response.Status)
			for _, output := range response.Output {
				item := output.OfRealtimeConversationItemAssistantMessage
				if item.Type == "message" {
					for _, content := range item.Content {
						if content.Type == "output_text" {
							fmt.Print(content.Text)
						}
					}
				}
			}
		}
		if event.Type == terminal {
			return event, nil
		}
	}
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

static void handleEvent(RealtimeServerEvent event) {
  event
      .responseDone()
      .ifPresent(
          done -> {
            if (!done.response()
                .status()
                .filter(RealtimeResponse.Status.COMPLETED::equals)
                .isPresent())
              throw new IllegalStateException(
                  "Response ended with status "
                      + done.response().status()
                      + ": "
                      + done.response().statusDetails());
            System.out.println(done.response().output());
          });
}
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

internal static void HandleEvent(RealtimeServerUpdate update)
{
    if (update is RealtimeServerUpdateResponseDone completion && completion.Response.Status != RealtimeResponseStatus.Completed)
        throw new InvalidOperationException($"Response ended with status {completion.Response.Status}: {System.ClientModel.Primitives.ModelReaderWriter.Write(completion.Response)}");
    if (update is RealtimeServerUpdateResponseDone done)
    {
        foreach (RealtimeItem item in done.Response.OutputItems)
            Console.WriteLine(System.ClientModel.Primitives.ModelReaderWriter.Write(item));
    }
}
```

```ruby
response_done = connection.find do |event|
  next unless event.is_a?(OpenAI::Realtime::ResponseDoneEvent)

  puts("Response status: #{event.response.status}")
  Array(event.response.output).each do |item|
    next unless item.is_a?(OpenAI::Realtime::RealtimeConversationItemAssistantMessage)

    item.content.each do |content|
      puts(content.text) if content.type == :output_text
    end
  end
  true
end
raise "Connection closed before the response completed" unless response_done
```


While the model response is being generated, the server will emit a number of lifecycle events during the process. You can listen for these events, such as [`response.output_text.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_text.delta), to provide realtime feedback to users as the response is generated. A full listing of the events emitted by the server is found below under **related server events**. They are provided in the rough order of when they are emitted, along with relevant client-side events for text generation.

<table>
  <tr>
    <th>Related client events</th>
    <th>Related server events</th>
  </tr>
  <tr>
    <td>
      [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create)
      

      [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create)
    </td>
    <td>
      [`conversation.item.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#conversation.item.added)
      

      [`conversation.item.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#conversation.item.done)
      

      [`response.created`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.created)
      

      [`response.output_item.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_item.added)
      

      [`response.content_part.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.content_part.added)
      

      [`response.output_text.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_text.delta)
      

      [`response.output_text.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_text.done)
      

      [`response.content_part.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.content_part.done)
      

      [`response.output_item.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_item.done)
      

      [`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done)
      

      [`rate_limits.updated`](https://developers.openai.com/api/reference/resources/realtime/server-events#rate_limits.updated)
    </td>
  </tr>
</table>

<details id="python-sdk-connection">
<summary>Send text and read a response in Python</summary>

Install `openai[realtime]` and set `OPENAI_API_KEY`. Add `from openai import AsyncOpenAI`. In an async function, open `async with AsyncOpenAI() as client:` and nest `async with client.realtime.connect(model={JSON.stringify(RECOMMENDED_MODEL_REFERENCES.latestRealtimeVoiceModel.slug)}) as connection:` inside it. Run these snippets inside the connection block, using one event reader.

Add a user message to the conversation.

Send a conversation event

```python
await connection.conversation.item.create(
    item={
        "type": "message",
        "role": "user",
        "content": [{"type": "input_text", "text": "Hello!"}],
    }
)
```


To request a text reply too, use the following snippet instead. Choose one of these two send operations.

Send text and request a response

```python
await connection.conversation.item.create(
    item={
        "type": "message",
        "role": "user",
        "content": [{"type": "input_text", "text": "Hello!"}],
    }
)

await connection.response.create(
    response={"output_modalities": ["text"]}
)
```


Use this loop only to read a single text response.

Receive one text response

```python
import json

response_id = None
while True:
    event = await connection.recv()
    # Emit each received object as one JSON line, in wire order.
    print(json.dumps(event.to_dict()))
    if event.type == "error":
        raise RuntimeError(f"Realtime API error: {event.error}")
    if event.type == "response.created":
        if response_id is not None or not event.response.id:
            raise RuntimeError("Invalid response creation receipt")
        response_id = event.response.id
    if event.type == "response.done":
        response = event.response
        if (
            not response_id
            or response.id != response_id
            or response.status != "completed"
            or not response.output
            or not any(
                item.type == "message"
                and item.role == "assistant"
                and any(
                    part.type == "output_text" and part.text
                    for part in item.content
                )
                for item in response.output
            )
        ):
            raise RuntimeError("Expected a completed text response")
        return
```


</details>

## Audio inputs and outputs

One of the most powerful features of the Realtime API is voice-to-voice interaction with the model, without an intermediate text-to-speech or speech-to-text step. This enables lower latency for voice interfaces, and gives the model more data to work with around the tone and inflection of voice input.

### Voice options

Realtime sessions can be configured to use one of several built‑in voices when producing audio output. You can set the `voice` on session creation (or on a `response.create`) to control how the model sounds. Current voice options are `alloy`, `ash`, `ballad`, `coral`, `echo`, `sage`, `shimmer`, `verse`, `marin`, and `cedar`. Once the model has emitted audio in a session, the `voice` cannot be modified for that session. For best quality, we recommend using `marin` or `cedar`.

### Handling audio with WebRTC

If you are connecting to the Realtime API using WebRTC, the Realtime API is acting as a [peer connection](https://developer.mozilla.org/en-US/docs/Web/API/RTCPeerConnection) to your client. Audio output from the model is delivered to your client as a [remote media stream](https://developer.mozilla.org/en-US/docs/Web/API/MediaStream). Audio input to the model is collected using audio devices ([`getUserMedia`](https://developer.mozilla.org/en-US/docs/Web/API/MediaDevices/getUserMedia)), and media streams are added as tracks to the peer connection.

The example code from the [WebRTC connection guide](https://developers.openai.com/api/docs/guides/voice-webrtc.md?api=realtime) shows a basic example of configuring both local and remote audio using browser APIs:

```typescript
// Create a peer connection
const pc = new RTCPeerConnection();

// Set up to play remote audio from the model
const audioEl = document.createElement("audio");
audioEl.autoplay = true;
pc.ontrack = (e) => (audioEl.srcObject = e.streams[0]);

// Add local audio track for microphone input in the browser
const ms = await navigator.mediaDevices.getUserMedia({
  audio: true,
});
pc.addTrack(ms.getTracks()[0]);
```


The snippet above enables interaction with the Realtime API, but there's much more that can be done. For more examples of different kinds of user interfaces, check out the [WebRTC samples](https://github.com/webrtc/samples) repository. Live demos of these samples can also be [found here](https://webrtc.github.io/samples/).

Using [media captures and streams](https://developer.mozilla.org/en-US/docs/Web/API/Media_Capture_and_Streams_API) in the browser enables you to do things like turn microphones off and on, select which device to collect input from, and more.

### Client and server events for audio in WebRTC

By default, WebRTC clients don't need to send any client events to the Realtime API before sending audio inputs. Once a local audio track is added to the peer connection, your users can just start talking!

However, WebRTC clients still receive a number of server-sent lifecycle events as audio is moving back and forth between client and server over the peer connection. Examples include:

- When input is sent over the local media track, you will receive [`input_audio_buffer.speech_started`](https://developers.openai.com/api/reference/resources/realtime/server-events#input_audio_buffer.speech_started) events from the server.
- When local audio input stops, you'll receive the [`input_audio_buffer.speech_stopped`](https://developers.openai.com/api/reference/resources/realtime/server-events#input_audio_buffer.speech_stopped) event.
- You'll receive [delta events for the in-progress audio transcript](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio_transcript.delta).
- You'll receive a [`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done) event when the model has transcribed and completed sending a response.

Manipulating WebRTC APIs for media streams may give you all the control you need. However, it may occasionally be necessary to use lower-level interfaces for audio input and output. Refer to the WebSockets section below for more information and a listing of events required for granular audio input handling.

### Handling audio with WebSockets

When sending and receiving audio over a WebSocket, you will have a bit more work to do in order to send media from the client, and receive media from the server. Below, you'll find a table describing the flow of events during a WebSocket session that are necessary to send and receive audio over the WebSocket.

The events below are given in lifecycle order, though some events (like the `delta` events) may happen concurrently.

<table>
  <tr>
    <th>Lifecycle stage</th>
    <th>Client events</th>
    <th>Server events</th>
  </tr>
  <tr>
    <td>Session initialization</td>
    <td>
      [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update)
    </td>
    <td>
      [`session.created`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.created)
      

      [`session.updated`](https://developers.openai.com/api/reference/resources/realtime/server-events#session.updated)
    </td>
  </tr>
  <tr>
    <td>User audio input</td>
    <td>
      [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create)
      

      &nbsp;&nbsp;(send whole audio message)
      

      [`input_audio_buffer.append`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.append)
      

      &nbsp;&nbsp;(stream audio in chunks)
      

      [`input_audio_buffer.commit`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.commit)
      

      &nbsp;&nbsp;(used when VAD is disabled)
      

      [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create)
      

      &nbsp;&nbsp;(used when VAD is disabled)
    </td>
    <td>
      [`input_audio_buffer.speech_started`](https://developers.openai.com/api/reference/resources/realtime/server-events#input_audio_buffer.speech_started)
      

      [`input_audio_buffer.speech_stopped`](https://developers.openai.com/api/reference/resources/realtime/server-events#input_audio_buffer.speech_stopped)
      

      [`input_audio_buffer.committed`](https://developers.openai.com/api/reference/resources/realtime/server-events#input_audio_buffer.committed)
    </td>
  </tr>
  <tr>
    <td>Server audio output</td>
    <td>
      [`input_audio_buffer.clear`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.clear)
      

      &nbsp;&nbsp;(used when VAD is disabled)
    </td>
    <td>
      [`conversation.item.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#conversation.item.added)
      

      [`conversation.item.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#conversation.item.done)
      

      [`response.created`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.created)
      

      [`response.output_item.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_item.added)
      

      [`response.content_part.added`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.content_part.added)
      

      [`response.output_audio.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio.delta)
      

      [`response.output_audio.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio.done)
      

      [`response.output_audio_transcript.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio_transcript.delta)
      

      [`response.output_audio_transcript.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio_transcript.done)
      

      [`response.output_text.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_text.delta)
      

      [`response.output_text.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_text.done)
      

      [`response.content_part.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.content_part.done)
      

      [`response.output_item.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_item.done)
      

      [`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done)
      

      [`rate_limits.updated`](https://developers.openai.com/api/reference/resources/realtime/server-events#rate_limits.updated)
    </td>
  </tr>
</table>

### Streaming audio input to the server

To stream audio input to the server, you can use the [`input_audio_buffer.append`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.append) client event. This event requires you to send chunks of **Base64-encoded audio bytes** to the Realtime API over the socket. Each chunk cannot exceed 15 MB in size.

Set `session.audio.input.format` in [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update). For PCM, use `{"type": "audio/pcm", "rate": 24000}` and send 24 kHz mono audio.

Append audio input bytes to the conversation

```typescript
import fs from "fs";
import decodeAudio from "audio-decode";

// Converts Float32Array of audio data to PCM16 ArrayBuffer
function floatTo16BitPCM(float32Array: Float32Array) {
  const buffer = new ArrayBuffer(float32Array.length * 2);
  const view = new DataView(buffer);
  let offset = 0;
  for (let i = 0; i < float32Array.length; i++, offset += 2) {
    const sample = Math.max(-1, Math.min(1, float32Array[i]));
    view.setInt16(
      offset,
      Math.round(sample * (sample < 0 ? 0x8000 : 0x7fff)),
      true
    );
  }
  return buffer;
}

// Converts a Float32Array to base64-encoded PCM16 data
function base64EncodeAudio(float32Array: Float32Array<ArrayBufferLike>) {
  const arrayBuffer = floatTo16BitPCM(float32Array);
  let binary = "";
  let bytes = new Uint8Array(arrayBuffer);
  const chunkSize = 0x8000; // 32KB chunk size
  for (let i = 0; i < bytes.length; i += chunkSize) {
    let chunk = bytes.subarray(i, i + chunkSize);
    binary += String.fromCharCode(...chunk);
  }
  return btoa(binary);
}

// Fills the audio buffer with the contents of three files,
// then asks the model to generate a response.
const files = [
  "fixtures/sample1.wav",
  "fixtures/sample2.wav",
  "fixtures/sample3.wav",
];

// Manual commit and response creation require automatic turn detection off.
ws.send(
  JSON.stringify({
    type: "session.update",
    session: {
      type: "realtime",
      audio: { input: { turn_detection: null } },
    },
  })
);

for (const filename of files) {
  const audioFile = fs.readFileSync(filename);
  const audioBuffer = await decodeAudio(audioFile);
  if (
    audioBuffer.sampleRate !== 24000 ||
    audioBuffer.channelData.length !== 1
  ) {
    throw new Error("Expected 24 kHz mono audio: " + filename);
  }
  const channelData = audioBuffer.channelData[0];
  const base64Chunk = base64EncodeAudio(channelData);
  ws.send(
    JSON.stringify({
      type: "input_audio_buffer.append",
      audio: base64Chunk,
    })
  );
}

ws.send(JSON.stringify({ type: "input_audio_buffer.commit" }));
ws.send(
  JSON.stringify({
    type: "response.create",
    response: { output_modalities: ["audio"] },
  })
);
```

```python
import base64
import json
import struct
import soundfile as sf
from websocket import create_connection

# ... create websocket-client named ws ...


def float_to_16bit_pcm(float32_array):
    clipped = [max(-1.0, min(1.0, x)) for x in float32_array]
    pcm16 = b"".join(struct.pack("<h", min(32767, int(x * 32768))) for x in clipped)
    return pcm16


def base64_encode_audio(float32_array):
    pcm_bytes = float_to_16bit_pcm(float32_array)
    encoded = base64.b64encode(pcm_bytes).decode("ascii")
    return encoded


files = ["./path/to/sample1.wav", "./path/to/sample2.wav", "./path/to/sample3.wav"]

for filename in files:
    data, samplerate = sf.read(filename, dtype="float32")
    if samplerate != 24000 or data.ndim != 1:
        raise ValueError(f"Expected 24 kHz mono audio: {filename}")
    base64_chunk = base64_encode_audio(data)

    # Send the client event
    event = {"type": "input_audio_buffer.append", "audio": base64_chunk}
    ws.send(json.dumps(event))
```

```go
// audio contains mono PCM16 samples at 24 kHz.
for start := 0; start < len(audio); start += 9600 {
	end := min(start+9600, len(audio))
	if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfInputAudioBufferAppend(base64.StdEncoding.EncodeToString(audio[start:end]))); err != nil {
		return err
	}
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;
import java.util.Base64;

// Call for each PCM16, 24 kHz, mono chunk supplied by your audio source.
static void appendAudio(RealtimeConnection connection, byte[] pcmAudio) throws Exception {
  String base64Audio = Base64.getEncoder().encodeToString(pcmAudio);
  send(
      connection,
      RealtimeClientEvent.ofInputAudioBufferAppend(
          InputAudioBufferAppendEvent.builder().audio(base64Audio).build()));
}

// Retry only explicit admission rejections; these guarantee nothing was sent.
private static void send(RealtimeConnection connection, RealtimeClientEvent event)
    throws Exception {
  long deadline = System.nanoTime() + java.util.concurrent.TimeUnit.SECONDS.toNanos(5);
  while (true) {
    try {
      connection.send(event);
      return;
    } catch (com.openai.core.http.WebSocketWriteNotAttempted.Busy busy) {
      if (System.nanoTime() >= deadline) throw busy;
      Thread.sleep(10);
    }
  }
}
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

// Call for each PCM16, 24 kHz, mono chunk supplied by your audio source.
internal static async Task AppendAudioAsync(RealtimeSessionClient session, BinaryData pcmAudio, CancellationToken cancellationToken)
{
    await session.SendCommandAsync(new RealtimeClientCommandInputAudioBufferAppend(pcmAudio), cancellationToken);
}
```

```ruby
File.open("speech.pcm", "rb") do |audio|
  while (chunk = audio.read(9_600))
    connection.input_audio_buffer.append_bytes(chunk)
  end
end
```


### Send full audio messages

It is also possible to create conversation messages that are full audio recordings. Use the [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create) client event to create messages with `input_audio` content.

Create full audio input conversation items

```typescript
const fullAudio = "<a base64-encoded string of audio bytes>";

const event = {
  type: "conversation.item.create",
  item: {
    type: "message",
    role: "user",
    content: [
      {
        type: "input_audio",
        audio: fullAudio,
      },
    ],
  },
};

// WebRTC data channel and WebSocket both have .send()
dataChannel.send(JSON.stringify(event));
```

```python
fullAudio = "<a base64-encoded string of audio bytes>"

event = {
    "type": "conversation.item.create",
    "item": {
        "type": "message",
        "role": "user",
        "content": [
            {
                "type": "input_audio",
                "audio": fullAudio,
            }
        ],
    },
}

ws.send(json.dumps(event))
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfConversationItemCreate(realtime.RealtimeConversationItemUserMessageParam{
	Content: []realtime.RealtimeConversationItemUserMessageContentParam{
		{
			Audio: openai.String(base64.StdEncoding.EncodeToString(audio)),
			Type:  "input_audio",
		},
	},
})); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonMissing;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;
import java.util.Base64;

// Pass the complete PCM16, 24 kHz, mono recording from your application.
static void sendAudioItem(RealtimeConnection connection, byte[] pcmAudio) throws Exception {
  String fullAudio = Base64.getEncoder().encodeToString(pcmAudio);
  var event =
      RealtimeClientEvent.ofConversationItemCreate(
          ConversationItemCreateEvent.builder()
              .item(
                  RealtimeConversationItemUserMessage.builder()
                      .object_(JsonMissing.of())
                      .addContent(
                          RealtimeConversationItemUserMessage.Content.builder()
                              .type(RealtimeConversationItemUserMessage.Content.Type.INPUT_AUDIO)
                              .audio(fullAudio)
                              .build())
                      .build())
              .build());
  // Retry only explicit admission rejections; these guarantee nothing was sent.
  long deadline = System.nanoTime() + java.util.concurrent.TimeUnit.SECONDS.toNanos(5);
  while (true) {
    try {
      connection.send(event);
      return;
    } catch (com.openai.core.http.WebSocketWriteNotAttempted.Busy busy) {
      if (System.nanoTime() >= deadline) throw busy;
      Thread.sleep(10);
    }
  }
}
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

// Pass the complete PCM16, 24 kHz, mono recording from your application.
internal static async Task<string> SendAudioItemAsync(RealtimeSessionClient session, BinaryData pcmAudio, CancellationToken cancellationToken)
{
    RealtimeMessageItem item = RealtimeItem.CreateUserMessageItem([new RealtimeInputAudioMessageContentPart(pcmAudio)]);
    string itemId = Guid.NewGuid().ToString("N");
    item.Id = itemId;
    await session.SendCommandAsync(new RealtimeClientCommandConversationItemCreate(item), cancellationToken);
    return itemId;
}
```

```ruby
audio = Base64.strict_encode64(File.binread("speech.pcm"))

connection.conversation.items.create(
  type: :message,
  role: :user,
  content: [
    {
      type: :input_audio,
      audio: audio
    }
  ]
)

receipt = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)

  event.is_a?(OpenAI::Realtime::ConversationItemDone) &&
    event.item.is_a?(OpenAI::Realtime::RealtimeConversationItemUserMessage)
end
raise "Connection closed before the audio item was acknowledged" unless receipt
```


<details>
<summary>Send an audio file in Python</summary>

Use the [Python connection setup](#python-sdk-connection). Configure `session.audio.input.format` as 24 kHz PCM, as described above. Install `numpy` and `soundfile`. Replace `fixtures/audio.wav` with a 24 kHz mono WAV file.

Send an audio file

```python
import base64
from pathlib import Path

import numpy as np
import soundfile as sf

def float_to_pcm16(samples) -> bytes:
    if samples.ndim != 1 or not samples.size or not np.isfinite(samples).all():
        raise ValueError("Expected nonempty finite mono audio samples")
    # Scale by 32768 to preserve decoded PCM16 samples, then clip positive full scale.
    scaled = np.rint(np.clip(samples.astype(np.float64), -1, 1) * 32768)
    return np.clip(scaled, -32768, 32767).astype("<i2").tobytes()

def decode_audio(path: Path) -> bytes:
    samples, sample_rate = sf.read(path, dtype="float32", always_2d=True)
    if sample_rate != 24000 or samples.shape[1] != 1:
        raise ValueError("Expected 24 kHz mono audio")
    return float_to_pcm16(samples[:, 0])

audio = base64.b64encode(decode_audio(Path("fixtures/audio.wav"))).decode("ascii")

await connection.conversation.item.create(
    item={
        "type": "message",
        "role": "user",
        "content": [{"type": "input_audio", "audio": audio}],
    }
)

await connection.response.create(
    response={"output_modalities": ["audio"]}
)
```


Read and play the requested audio response with the WebSocket output steps below.

</details>

### Working with audio output from a WebSocket

**To play output audio back on a client device like a web browser, we recommend using WebRTC rather than WebSockets**. WebRTC will be more robust sending media to client devices over uncertain network conditions.

To work with audio output in server-to-server applications using a WebSocket, you will need to listen for [`response.output_audio.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio.delta) events containing the Base64-encoded chunks of audio data from the model. You will either need to buffer these chunks and write them out to a file, or maybe immediately stream them to another source like [a phone call with Twilio](https://www.twilio.com/en-us/blog/twilio-openai-realtime-api-launch-integration).




Read audio chunks from [`response.output_audio.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio.delta) and the transcript from [`response.output_audio_transcript.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.output_audio_transcript.done). Neither that transcript event nor `response.output_audio.done` means local audio playback has finished. Both completion events can also arrive when a response is interrupted, incomplete, or canceled.




The format of the output chunks can be configured either for the entire session, or per response.

- Session: `session.audio.output.format` in [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update)
- Response: `response.audio.output.format` in [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create)

Listen for response.output_audio.delta events

```typescript
function handleEvent(message: { toString: () => string }) {
  const serverEvent = JSON.parse(message.toString());
  if (serverEvent.type === "response.output_audio.delta") {
    const audio = Buffer.from(serverEvent.delta, "base64");
    console.log(`Received ${audio.length} audio bytes`);
  }
}

// Listen for server messages (WebSocket)
ws.on("message", handleEvent);
```

```python
def on_message(ws, message):
    server_event = json.loads(message)
    if server_event["type"] == "response.output_audio.delta":
        # Access Base64-encoded audio chunks:
        print(server_event["delta"])
```

```go
func receiveUntil(ctx context.Context, conn *realtime.RealtimeConnection, terminal string) (realtime.RealtimeServerEventUnion, error) {
	for {
		event, err := conn.Recv(ctx)
		if err != nil {
			return event, fmt.Errorf("waiting for %s: %w", terminal, err)
		}
		if event.Type == "response.output_audio.delta" {
			audio, err := base64.StdEncoding.DecodeString(event.OfResponseAudioDeltaEvent.Delta)
			if err != nil {
				return event, err
			}
			fmt.Printf("Received %d audio bytes\n", len(audio))
		}
		if event.Type == "error" {
			return event, fmt.Errorf("Realtime API error: %s", event.OfRealtimeErrorEvent.Error.Message)
		}
		if event.Type == "response.done" && event.OfResponseDoneEvent.Response.Status != "completed" {
			return event, fmt.Errorf("response ended with status %s", event.OfResponseDoneEvent.Response.Status)
		}
		if event.Type == terminal {
			return event, nil
		}
	}
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

static void handleEvent(RealtimeServerEvent event) {
  event.responseOutputAudioDelta().ifPresent(delta -> System.out.println(delta.delta()));
}
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

internal static void HandleEvent(RealtimeServerUpdate update)
{
    if (update is RealtimeServerUpdateResponseOutputAudioDelta delta)
        Console.WriteLine(Convert.ToBase64String(delta.Delta.ToArray()));
}
```

```ruby
response_done = connection.find do |event|
  case event
  when OpenAI::Realtime::ResponseAudioDeltaEvent
    audio_bytes = Base64.strict_decode64(event.delta)
    puts("Received #{audio_bytes.bytesize} audio bytes")
  when OpenAI::Realtime::RealtimeErrorEvent
    raise event.error.message
  when OpenAI::Realtime::ResponseDoneEvent
    raise "Response failed: #{event.response.status}" unless event.response.status == :completed

    true
  end
end
raise "Connection closed before the response completed" unless response_done
```


## Image inputs

`gpt-realtime-2` and `gpt-realtime` also support image input. You can attach an image as a content part in a user message, and the model can incorporate what’s in the image when it responds.

Add an image to the conversation

```typescript
const base64Image = "<a base64-encoded string of image bytes>";

const event = {
  type: "conversation.item.create",
  item: {
    type: "message",
    role: "user",
    content: [
      {
        type: "input_image",
        image_url: `data:image/{format};base64,${base64Image}`,
      },
    ],
  },
};

// WebRTC data channel and WebSocket both have .send()
dataChannel.send(JSON.stringify(event));
```

```python
import base64
import io
from pathlib import Path

from PIL import Image

def image_data_url(path: Path) -> str:
    image_bytes = path.read_bytes()
    with Image.open(io.BytesIO(image_bytes)) as image:
        mime = {"PNG": "image/png", "JPEG": "image/jpeg"}.get(image.format)
        if mime is None:
            raise ValueError("Expected a PNG or JPEG image")
        image.verify()
    return f"data:{mime};base64,{base64.b64encode(image_bytes).decode('ascii')}"

image_url = image_data_url(Path("image.png"))

await connection.conversation.item.create(
    item={
        "type": "message",
        "role": "user",
        "content": [{"type": "input_image", "image_url": image_url}],
    }
)
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfConversationItemCreate(realtime.RealtimeConversationItemUserMessageParam{
	Content: []realtime.RealtimeConversationItemUserMessageContentParam{
		{
			ImageURL: openai.String("data:image/png;base64," + base64.StdEncoding.EncodeToString(image)),
			Type:     "input_image",
		},
		{
			Text: openai.String("Describe this image."),
			Type: "input_text",
		},
	},
})); err != nil {
	return err
}

if err := conn.Send(ctx, realtime.RealtimeClientEventUnionParam{
	OfResponseCreate: &realtime.ResponseCreateEventParam{
		Response: realtime.RealtimeResponseCreateParams{
			OutputModalities: []string{"text"},
		},
	},
}); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonMissing;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Base64;

connection.send(
    RealtimeClientEvent.ofConversationItemCreate(
        ConversationItemCreateEvent.builder()
            .item(
                RealtimeConversationItemUserMessage.builder()
                    .object_(JsonMissing.of())
                    .addContent(
                        RealtimeConversationItemUserMessage.Content.builder()
                            .type(
                                RealtimeConversationItemUserMessage.Content.Type.INPUT_IMAGE)
                            .imageUrl(
                                "data:image/png;base64,"
                                    + Base64.getEncoder()
                                        .encodeToString(
                                            Files.readAllBytes(Path.of("image.png"))))
                            .build())
                    .addContent(
                        RealtimeConversationItemUserMessage.Content.builder()
                            .type(RealtimeConversationItemUserMessage.Content.Type.INPUT_TEXT)
                            .text("Describe this image.")
                            .build())
                    .build())
            .build()));
connection.send(
    RealtimeClientEvent.ofResponseCreate(
        ResponseCreateEvent.builder()
            .response(
                RealtimeResponseCreateParams.builder()
                    .addOutputModality(RealtimeResponseCreateParams.OutputModality.TEXT)
                    .build())
            .build()));
while (true) {
  var event = connection.receive();
  if (event.error().isPresent())
    throw new IllegalStateException(event.error().orElseThrow().toString());
  if (event.responseDone().isPresent()) {
    var response = event.responseDone().orElseThrow().response();
    if (!response.status().filter(RealtimeResponse.Status.COMPLETED::equals).isPresent())
      throw new IllegalStateException("Response did not complete: " + response.status());
    break;
  }
}
```

```csharp
using OpenAI.Realtime;
#pragma warning disable OPENAI002

RealtimeMessageItem item = RealtimeItem.CreateUserMessageItem([new RealtimeInputImageMessageContentPart(new Uri("data:image/png;base64," + Convert.ToBase64String(File.ReadAllBytes("image.png"))))]);
item.Id = Guid.NewGuid().ToString("N");
await session.SendCommandAsync(new RealtimeClientCommandConversationItemCreate(item), timeout.Token);
```

```ruby
encoded_image = Base64.strict_encode64(File.binread("image.png"))

connection.conversation.items.create(
  type: :message,
  role: :user,
  content: [
    {
      type: :input_image,
      image_url: "data:image/png;base64,#{encoded_image}"
    },
    {
      type: :input_text,
      text: "Describe this image."
    }
  ]
)
connection.response.create(output_modalities: [:text])

completion = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)

  event.is_a?(OpenAI::Realtime::ResponseDoneEvent)
end
unless completion.is_a?(OpenAI::Realtime::ResponseDoneEvent) && completion.response.status == :completed
  raise "The Realtime response did not complete"
end
```


## Voice activity detection

By default, Realtime sessions have **voice activity detection (VAD)** enabled, which means the API will determine when the user has started or stopped speaking and respond automatically.

Read more about how to configure VAD in our [voice activity detection](https://developers.openai.com/api/docs/guides/realtime-vad.md) guide.

### Disable VAD

VAD can be disabled by setting `turn_detection` to `null` with the [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) client event. This can be useful for interfaces where you would like to take granular control over audio input, like [push to talk](https://en.wikipedia.org/wiki/Push-to-talk) interfaces.

When VAD is disabled, the client will have to manually emit some additional client events to trigger audio responses:

- Manually send [`input_audio_buffer.commit`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.commit), which will create a new user input item for the conversation.
- Manually send [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) to trigger an audio response from the model.
- Send [`input_audio_buffer.clear`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.clear) before beginning a new user input.

### Keep VAD, but disable automatic responses

If you would like to keep VAD mode enabled, but would just like to retain the ability to manually decide when a response is generated, you can set `turn_detection.interrupt_response` and `turn_detection.create_response` to `false` with the [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) client event. This will retain all the behavior of VAD but not automatically create new Responses. Clients can trigger these manually with a [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) event.

This can be useful for moderation or input validation or RAG patterns, where you're comfortable trading a bit more latency in the interaction for control over inputs.

## Create responses outside the default conversation

By default, all responses generated during a session are added to the session's conversation state (the "default conversation"). However, you may want to generate model responses outside the context of the session's default conversation, or have multiple responses generated concurrently. You might also want to have more granular control over which conversation items are considered while the model generates a response (for example, only the last N number of turns).

Generating "out-of-band" responses which are not added to the default conversation state is possible by setting the `response.conversation` field to the string `none` when creating a response with the [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) client event.

When creating an out-of-band response, you will probably also want some way to identify which server-sent events pertain to this response. You can provide `metadata` for your model response that will help you identify which response is being generated for this client-sent event.

Create an out-of-band model response

```typescript
const prompt = `
Analyze the conversation so far. If it is related to support, output
"support". If it is related to sales, output "sales".
`;

  const event = {
    type: "response.create",
    response: {
      // Setting to "none" indicates the response is out of band
      // and will not be added to the default conversation
      conversation: "none",

      // Set metadata to help identify responses sent back from the model
      metadata: { topic: "classification" },

      // Set any other available response fields
      output_modalities: ["text"],
      instructions: prompt,
    },
  };

  // WebRTC data channel and WebSocket both have .send()
  ws.send(JSON.stringify(event));
```

```python
prompt = """
Analyze the conversation so far. If it is related to support, output
"support". If it is related to sales, output "sales".
"""

event = {
    "type": "response.create",
    "response": {
        # Setting to "none" indicates the response is out of band,
        # and will not be added to the default conversation
        "conversation": "none",
        # Set metadata to help identify responses sent back from the model
        "metadata": {"topic": "classification"},
        # Set any other available response fields
        "output_modalities": ["text"],
        "instructions": prompt,
    },
}

ws.send(json.dumps(event))
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventUnionParam{
	OfResponseCreate: &realtime.ResponseCreateEventParam{
		Response: realtime.RealtimeResponseCreateParams{
			Instructions: openai.String("\nAnalyze the conversation so far. If it is related to support, output\n\"support\". If it is related to sales, output \"sales\".\n"),
			Metadata: shared.Metadata{
				"topic": "classification",
			},
			Conversation:     "none",
			OutputModalities: []string{"text"},
		},
	},
}); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonValue;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

connection.send(
    RealtimeClientEvent.ofResponseCreate(
        ResponseCreateEvent.builder()
            .response(
                RealtimeResponseCreateParams.builder()
                    .conversation("none")
                    .metadata(
                        RealtimeResponseCreateParams.Metadata.builder()
                            .putAdditionalProperty("topic", JsonValue.from("classification"))
                            .build())
                    .addOutputModality(RealtimeResponseCreateParams.OutputModality.TEXT)
                    .instructions(
                        "Analyze the conversation so far. If it is related to support, output \"support\". If it is related to sales, output \"sales\".")
                    .build())
            .build()));
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

await session.SendCommandAsync(new RealtimeClientCommandResponseCreate
{
    ResponseOptions = new()
    {
        DefaultConversationConfiguration = RealtimeResponseDefaultConversationConfiguration.None,
        Metadata = new Dictionary<string, BinaryData>
        {
            ["topic"] = BinaryData.FromObjectAsJson("classification")
        },
        OutputModalities =
        {
            RealtimeOutputModality.Text
        },
        Instructions = "Analyze the conversation so far. If it is related to support, output \"support\". If it is related to sales, output \"sales\"."
    }
}, timeout.Token);
```

```ruby
connection.response.create(
  conversation: :none,
  metadata: { topic: "classification" },
  output_modalities: [:text],
  instructions: "Classify the conversation as support or sales."
)

response_done = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)
  next unless event.is_a?(OpenAI::Realtime::ResponseDoneEvent)

  raise "Response failed: #{event.response.status}" unless event.response.status == :completed

  true
end
raise "Connection closed before the response completed" unless response_done
```


Now, when you listen for the [`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done) server event, you can identify the result of your out-of-band response.

Create an out-of-band model response

```typescript
function handleEvent(message: import("ws").RawData | MessageEvent<string>) {
  const data = "data" in message ? message.data : message.toString();
  const serverEvent = JSON.parse(data);
  if (
    serverEvent.type === "response.done" &&
    serverEvent.response.metadata?.topic === "classification"
  ) {
    const { response } = serverEvent;
    if (response.status !== "completed" || response.output.length === 0) {
      throw new Error(
        "Classification response ended with status " + response.status
      );
    }
    console.log(response.output[0]);
  }
}

// Listen for server messages (WebRTC)
// dataChannel.addEventListener("message", handleEvent);

// Listen for server messages (WebSocket)
ws.on("message", handleEvent);
```

```python
def on_message(ws, message):
    server_event = json.loads(message)
    if server_event["type"] != "response.done":
        return
    response = server_event["response"]
    if (response.get("metadata") or {}).get("topic") != "classification":
        return
    if response["status"] != "completed" or not response["output"]:
        raise RuntimeError(
            f"Classification response ended with status {response['status']}"
        )
    print(response["output"][0])
```

```go
func receiveUntil(ctx context.Context, conn *realtime.RealtimeConnection, terminal string) (realtime.RealtimeServerEventUnion, error) {
	for {
		event, err := conn.Recv(ctx)
		if err != nil {
			return event, fmt.Errorf("waiting for %s: %w", terminal, err)
		}
		if event.Type == "error" {
			return event, fmt.Errorf("Realtime API error: %s", event.OfRealtimeErrorEvent.Error.Message)
		}
		if event.Type == "response.done" && event.OfResponseDoneEvent.Response.Metadata["topic"] != "classification" {
			continue
		}
		if event.Type == "response.done" && event.OfResponseDoneEvent.Response.Status != "completed" {
			return event, fmt.Errorf("response ended with status %s", event.OfResponseDoneEvent.Response.Status)
		}
		if event.Type == "response.done" {
			response := event.OfResponseDoneEvent.Response
			fmt.Println("Response status:", response.Status)
			for _, output := range response.Output {
				item := output.OfRealtimeConversationItemAssistantMessage
				if item.Type == "message" {
					for _, content := range item.Content {
						if content.Type == "output_text" {
							fmt.Print(content.Text)
						}
					}
				}
			}
		}
		if event.Type == terminal {
			return event, nil
		}
	}
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonValue;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;

static boolean handleEvent(RealtimeServerEvent event) {
  if (event.responseDone().isEmpty()) return false;
  var response = event.responseDone().orElseThrow().response();
  if (!response
      .metadata()
      .map(m -> m._additionalProperties().get("topic"))
      .flatMap(JsonValue::asString)
      .filter("classification"::equals)
      .isPresent()) return false;
  if (!response.status().filter(RealtimeResponse.Status.COMPLETED::equals).isPresent())
    throw new IllegalStateException(
        "Response ended with status " + response.status() + ": " + response.statusDetails());
  System.out.println(response.output());
  return true;
}
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

internal static bool HandleEvent(RealtimeServerUpdate update)
{
    if (update is not RealtimeServerUpdateResponseDone done ||
        !done.Response.Metadata.TryGetValue("topic", out BinaryData? topic) ||
        topic.ToObjectFromJson<string>() != "classification")
        return false;
    if (done.Response.Status != RealtimeResponseStatus.Completed)
        throw new InvalidOperationException($"Response ended with status {done.Response.Status}: {System.ClientModel.Primitives.ModelReaderWriter.Write(done.Response)}");
    foreach (RealtimeItem item in done.Response.OutputItems)
        Console.WriteLine(System.ClientModel.Primitives.ModelReaderWriter.Write(item));
    return true;
}
```

```ruby
response_done = connection.find do |event|
  next unless event.is_a?(OpenAI::Realtime::ResponseDoneEvent)
  next unless event.response.metadata&.fetch(:topic, nil) == "classification"

  puts("Classification response completed: #{event.response.status}")
  Array(event.response.output).each do |item|
    next unless item.is_a?(OpenAI::Realtime::RealtimeConversationItemAssistantMessage)

    item.content.each do |content|
      puts("Classification: #{content.text}") if content.type == :output_text
    end
  end
  true
end
raise "Connection closed before the response completed" unless response_done
```


### Create a custom context for responses

You can also construct a custom context that the model will use to generate a response, outside the default/current conversation. This can be done using the `input` array on a [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) client event. You can use new inputs, or reference existing input items in the conversation by ID.

These examples send the same `response.create` protocol event with an existing item reference and a new message. Python and TypeScript send JSON directly; Go uses its typed response-input helpers, and Ruby uses its Realtime connection helper. Java and .NET use their managed SDK connections with generic JSON options because their typed item models do not include `item_reference`.

Create an out-of-band response with custom context

```typescript
const existingItemId = "item_pizza";
ws.send(
  JSON.stringify({
    type: "conversation.item.create",
    item: {
      id: existingItemId,
      type: "message",
      role: "user",
      content: [
        { type: "input_text", text: "We are ordering pizza for dinner." },
      ],
    },
  })
);
const event = {
  type: "response.create",
  response: {
    conversation: "none",
    metadata: { topic: "pizza" },
    output_modalities: ["text"],

    // Create a custom input array for this request with whatever context
    // is appropriate
    input: [
      // potentially include existing conversation items:
      {
        type: "item_reference",
        id: existingItemId,
      },
      {
        type: "message",
        role: "user",
        content: [
          {
            type: "input_text",
            text: "Is it okay to put pineapple on pizza?",
          },
        ],
      },
    ],
  },
};

// WebRTC data channel and WebSocket both have .send()
ws.send(JSON.stringify(event));
```

```python
import json

existing_item_id = "item_pizza"
ws.send(
    json.dumps(
        {
            "type": "conversation.item.create",
            "item": {
                "id": existing_item_id,
                "type": "message",
                "role": "user",
                "content": [
                    {"type": "input_text", "text": "We are ordering pizza for dinner."}
                ],
            },
        }
    )
)

event = {
    "type": "response.create",
    "response": {
        "conversation": "none",
        "metadata": {"topic": "pizza"},
        "output_modalities": ["text"],
        # Create a custom input array for this request with whatever
        # context is appropriate
        "input": [
            # potentially include existing conversation items:
            {"type": "item_reference", "id": existing_item_id},
            # include new content as well
            {
                "type": "message",
                "role": "user",
                "content": [
                    {
                        "type": "input_text",
                        "text": "Is it okay to put pineapple on pizza?",
                    }
                ],
            },
        ],
    },
}

ws.send(json.dumps(event))
```

```go
existingItemID := "item_pizza"
if err := conn.Send(ctx, realtime.RealtimeClientEventParamOfConversationItemCreate(realtime.RealtimeConversationItemUserMessageParam{
	ID: openai.String(existingItemID),
	Content: []realtime.RealtimeConversationItemUserMessageContentParam{
		{Type: "input_text", Text: openai.String("We are ordering pizza for dinner.")},
	},
})); err != nil {
	return err
}

if err := conn.SendResponseCreate(ctx, realtime.ResponseCreateEventParam{
	Response: realtime.RealtimeResponseCreateParams{
		Conversation:     "none",
		Metadata:         shared.Metadata{"topic": "pizza"},
		OutputModalities: []string{"text"},
	},
}, []realtime.ResponseInput{
	realtime.ResponseInputReference(existingItemID),
	realtime.ResponseInputItem(realtime.ConversationItemUnionParam{
		OfRealtimeUserMessageItem: &realtime.RealtimeConversationItemUserMessageParam{
			Content: []realtime.RealtimeConversationItemUserMessageContentParam{
				{Type: "input_text", Text: openai.String("Is it okay to put pineapple on pizza?")},
			},
		},
	}),
}); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.core.JsonMissing;
import com.openai.core.JsonValue;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;
import java.util.List;
import java.util.Map;

String existingItemId = "item_pizza";
connection.send(
    RealtimeClientEvent.ofConversationItemCreate(
        ConversationItemCreateEvent.builder()
            .item(
                RealtimeConversationItemUserMessage.builder()
                    .object_(JsonMissing.of())
                    .id(existingItemId)
                    .addContent(
                        RealtimeConversationItemUserMessage.Content.builder()
                            .type(RealtimeConversationItemUserMessage.Content.Type.INPUT_TEXT)
                            .text("We are ordering pizza for dinner.")
                            .build())
                    .build())
            .build()));

connection.send(
    RealtimeClientEvent.ofResponseCreate(
        ResponseCreateEvent.builder()
            .response(
                RealtimeResponseCreateParams.builder()
                    .conversation("none")
                    .metadata(
                        RealtimeResponseCreateParams.Metadata.builder()
                            .putAdditionalProperty("topic", JsonValue.from("pizza"))
                            .build())
                    .addOutputModality(RealtimeResponseCreateParams.OutputModality.TEXT)
                    // The SDK has no typed item_reference variant. Supply protocol JSON.
                    .putAdditionalProperty(
                        "input",
                        JsonValue.from(
                            List.of(
                                Map.of("type", "item_reference", "id", existingItemId),
                                Map.of(
                                    "type",
                                    "message",
                                    "role",
                                    "user",
                                    "content",
                                    List.of(
                                        Map.of(
                                            "type",
                                            "input_text",
                                            "text",
                                            "Is it okay to put pineapple on pizza?"))))))
                    .build())
            .build()));
```

```csharp
using System.ClientModel.Primitives;
using OpenAI.Realtime;

#pragma warning disable OPENAI002

string existingItemId = "item_pizza";
RealtimeMessageItem item = RealtimeItem.CreateUserMessageItem("We are ordering pizza for dinner.");
item.Id = existingItemId;
await session.SendCommandAsync(new RealtimeClientCommandConversationItemCreate(item), timeout.Token);

// The SDK has no typed item_reference variant. Send a protocol JSON command.
await session.SendCommandAsync(BinaryData.FromObjectAsJson(new
{
    type = "response.create",
    response = new
    {
        conversation = "none",
        metadata = new { topic = "pizza" },
        output_modalities = new List<string> { "text" },
        input = new object[]
        {
            new { type = "item_reference", id = existingItemId },
            new
            {
                type = "message",
                role = "user",
                content = new[] { new { type = "input_text", text = "Is it okay to put pineapple on pizza?" } }
            }
        }
    }
}), new RequestOptions { CancellationToken = timeout.Token });
```

```ruby
existing_item_id = "item_order"
connection.conversation.items.create(
  id: existing_item_id,
  type: :message,
  role: :user,
  content: [
    {
      type: :input_text,
      text: "Order ORD-123 has not arrived."
    }
  ]
)

connection.response.create(
  conversation: :none,
  metadata: { topic: "classification" },
  output_modalities: [:text],
  input: [
    {
      type: :item_reference,
      id: existing_item_id
    },
    {
      type: :message,
      role: :user,
      content: [
        {
          type: :input_text,
          text: "Classify this issue: my order is late."
        }
      ]
    }
  ]
)
```


### Create responses with no context

You can also insert responses into the default conversation, ignoring all other instructions and context. Do this by setting `input` to an empty array.

Insert no-context model responses into the default conversation

```typescript
const prompt = `
Say exactly the following:
I'm a little teapot, short and stout!
This is my handle, this is my spout!
`;

  const event = {
    type: "response.create",
    response: {
      // An empty input array removes existing context
      input: [],
      output_modalities: ["text"],
      instructions: prompt,
    },
  };

  // WebRTC data channel and WebSocket both have .send()
  ws.send(JSON.stringify(event));
```

```python
prompt = """
Say exactly the following:
I'm a little teapot, short and stout!
This is my handle, this is my spout!
"""

event = {
    "type": "response.create",
    "response": {
        "output_modalities": ["text"],
        # An empty input array removes all prior context
        "input": [],
        "instructions": prompt,
    },
}

ws.send(json.dumps(event))
```

```go
if err := conn.Send(ctx, realtime.RealtimeClientEventUnionParam{
	OfResponseCreate: &realtime.ResponseCreateEventParam{
		Response: realtime.RealtimeResponseCreateParams{
			Instructions:     openai.String("\nSay exactly the following:\nI'm a little teapot, short and stout!\nThis is my handle, this is my spout!\n"),
			Input:            []realtime.ConversationItemUnionParam{},
			OutputModalities: []string{"text"},
		},
	},
}); err != nil {
	return err
}
```

```java
import com.openai.client.okhttp.OkHttpClient;
import com.openai.core.ClientOptions;
import com.openai.helpers.RealtimeConnection;
import com.openai.helpers.RealtimeWebSocketOptions;
import com.openai.models.realtime.*;
import java.util.List;

connection.send(
    RealtimeClientEvent.ofResponseCreate(
        ResponseCreateEvent.builder()
            .response(
                RealtimeResponseCreateParams.builder()
                    .addOutputModality(RealtimeResponseCreateParams.OutputModality.TEXT)
                    .input(List.of())
                    .instructions(
                        "Say exactly the following: I'm a little teapot, short and stout! This is my handle, this is my spout!")
                    .build())
            .build()));
```

```csharp
using OpenAI.Realtime;

#pragma warning disable OPENAI002

RealtimeResponseOptions options = new()

{
    OutputModalities = { RealtimeOutputModality.Text },
    Instructions = "Say exactly the following: I'm a little teapot, short and stout! This is my handle, this is my spout!"

};
options.InputItems.Clear();
// An explicitly empty list excludes conversation context.
await session.SendCommandAsync(new RealtimeClientCommandResponseCreate
{
    ResponseOptions = options
}, timeout.Token);
```

```ruby
connection.response.create(
  input: [],
  output_modalities: [:text],
  instructions: "Generate a concise greeting without conversation context."
)

response_done = connection.find do |event|
  raise event.error.message if event.is_a?(OpenAI::Realtime::RealtimeErrorEvent)
  next unless event.is_a?(OpenAI::Realtime::ResponseDoneEvent)

  raise "Response failed: #{event.response.status}" unless event.response.status == :completed

  true
end
raise "Connection closed before the response completed" unless response_done
```


## Function calling

The Realtime models also support **function calling**, which enables you to execute custom code to extend the capabilities of the model. Here's how it works at a high level:

1. When [updating the session](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) or [creating a response](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create), you can specify a list of available functions for the model to call.
1. If when processing input, the model determines it should make a function call, it will add items to the conversation representing arguments to a function call.
1. When the client detects conversation items that contain function call arguments, it will execute custom code using those arguments
1. When the custom code has been executed, the client will create new conversation items that contain the output of the function call, and ask the model to respond.

Let's see how this would work in practice by adding a callable function that will provide today's horoscope to users of the model. We'll show the shape of the client event objects that need to be sent, and what the server will emit in turn.

### Configure callable functions

First, we must give the model a selection of functions it can call based on user input. Available functions can be configured either at the session level, or the individual response level.

- Session: `session.tools` property in [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update)
- Response: `response.tools` property in [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create)

Here's an example client event payload for a `session.update` that configures a horoscope generation function, that takes a single argument (the astrological sign for which the horoscope should be generated):

[`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update)

```json
{
  "type": "session.update",
  "session": {
    "tools": [
      {
        "type": "function",
        "name": "generate_horoscope",
        "description": "Give today's horoscope for an astrological sign.",
        "parameters": {
          "type": "object",
          "properties": {
            "sign": {
              "type": "string",
              "description": "The sign for the horoscope.",
              "enum": [
                "Aries",
                "Taurus",
                "Gemini",
                "Cancer",
                "Leo",
                "Virgo",
                "Libra",
                "Scorpio",
                "Sagittarius",
                "Capricorn",
                "Aquarius",
                "Pisces"
              ]
            }
          },
          "required": ["sign"]
        }
      }
    ],
    "tool_choice": "auto"
  }
}
```

The `description` fields for the function and the parameters help the model choose whether or not to call the function, and what data to include in each parameter. If the model receives input that indicates the user wants their horoscope, it will call this function with a `sign` parameter.

<details>
<summary>Configure a weather tool in Python</summary>

Use the [Python connection setup](#python-sdk-connection). Replace the session's tool list with `get_weather` as an alternative to the horoscope example. Use a weather prompt and its `location` argument throughout this flow.

Define a weather tool

```python
tool = {
    "type": "function",
    "name": "get_weather",
    "description": "Get the current weather",
    "parameters": {
        "type": "object",
        "required": ["location"],
        "properties": {"location": {"type": "string"}},
    },
}

await connection.session.update(
    session={"type": "realtime", "tools": [tool]}
)
```


</details>

### Detect when the model wants to call a function

Based on inputs to the model, the model may decide to call a function in order to generate the best response. Let's say our application adds the following conversation item with a [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create) event and then creates a response:

```json
{
  "type": "conversation.item.create",
  "item": {
    "type": "message",
    "role": "user",
    "content": [
      {
        "type": "input_text",
        "text": "What is my horoscope? I am an aquarius."
      }
    ]
  }
}
```

Followed by a [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) client event to generate a response:

```json
{
  "type": "response.create"
}
```

Instead of immediately returning a text or audio response, the model will instead generate a response that contains the arguments that should be passed to a function in the developer's application. You can listen for realtime updates to function call arguments using the [`response.function_call_arguments.delta`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.function_call_arguments.delta) server event, but `response.done` will also have the complete data we need to call our function.

[`response.done`](https://developers.openai.com/api/reference/resources/realtime/server-events#response.done)

```json
{
  "type": "response.done",
  "event_id": "event_AeqLA8iR6FK20L4XZs2P6",
  "response": {
    "object": "realtime.response",
    "id": "resp_AeqL8XwMUOri9OhcQJIu9",
    "status": "completed",
    "status_details": null,
    "output": [
      {
        "object": "realtime.item",
        "id": "item_AeqL8gmRWDn9bIsUM2T35",
        "type": "function_call",
        "status": "completed",
        "name": "generate_horoscope",
        "call_id": "call_sHlR7iaFwQ2YQOqm",
        "arguments": "{\"sign\":\"Aquarius\"}"
      }
    ]
  }
}
```

In the JSON emitted by the server, we can detect that the model wants to call a custom function:

| Property                       | Function calling purpose                                                                                                   |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| `response.output[0].type`      | When set to `function_call`, indicates this response contains arguments for a named function call.                         |
| `response.output[0].name`      | The name of the configured function to call, in this case `generate_horoscope`                                             |
| `response.output[0].arguments` | A JSON string containing arguments to the function. In our case, `"{\"sign\":\"Aquarius\"}"`.                              |
| `response.output[0].call_id`   | A system-generated ID for this function call - **you will need this ID to pass a function call result back to the model**. |

Given this information, we can execute code in our application to generate the horoscope, and then provide that information back to the model so it can generate a response.

<details>
<summary>Read function-call events in Python</summary>

Reuse the [Python connection setup](#python-sdk-connection). For the weather flow, write one `async for event in connection:` reader and use these helpers inside it. Select each helper by checking `event.type`.

For `response.function_call_arguments.delta`, call `argument_delta_event(event)`. Wait for completed arguments before parsing the JSON or calling your function.

Inspect an argument delta

```python
from openai.types.realtime import ResponseFunctionCallArgumentsDeltaEvent

def argument_delta_event(
    event: ResponseFunctionCallArgumentsDeltaEvent,
) -> dict[str, object]:
    return {
        "event_id": event.event_id,
        "type": event.type,
        "response_id": event.response_id,
        "item_id": event.item_id,
        "output_index": event.output_index,
        "call_id": event.call_id,
        "delta": event.delta,
    }
```


For `response.function_call_arguments.done`, call `argument_done_event(event)`. Parse and validate the complete `arguments` string before calling your function.

Inspect completed arguments

```python
from openai.types.realtime import ResponseFunctionCallArgumentsDoneEvent

def argument_done_event(
    event: ResponseFunctionCallArgumentsDoneEvent,
) -> dict[str, object]:
    return {
        "event_id": event.event_id,
        "type": event.type,
        "response_id": event.response_id,
        "item_id": event.item_id,
        "output_index": event.output_index,
        "call_id": event.call_id,
        "name": event.name,
        "arguments": event.arguments,
    }
```


For `conversation.item.done`, check `event.item.type == "function_call"` and call `function_call_message_event(event)`. Keep its `call_id` for the result.

Inspect a completed function item

```python
from openai.types.realtime import ConversationItemDone

def function_call_message_event(event: ConversationItemDone) -> dict[str, object]:
    if event.item.type != "function_call":
        raise ValueError("Expected a function-call conversation item")
    return {
        "event_id": event.event_id,
        "type": event.type,
        "previous_item_id": event.previous_item_id,
        "item": {
            "id": event.item.id,
            "type": event.item.type,
            "status": event.item.status,
            "name": event.item.name,
            "call_id": event.item.call_id,
            "arguments": event.item.arguments,
        },
    }
```


On `response.done`, handle a completed `function_call` in `event.response.output` by returning its result as shown below. Keep reading through the follow-up response.

</details>

### Provide the results of a function call to the model

Upon receiving a response from the model with arguments to a function call, your application can execute code that satisfies the function call. This could be anything you want, like talking to external APIs or accessing databases.

Once you are ready to give the model the results of your custom code, you can create a new conversation item containing the result via the [`conversation.item.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.create) client event.

```json
{
  "type": "conversation.item.create",
  "item": {
    "type": "function_call_output",
    "call_id": "call_sHlR7iaFwQ2YQOqm",
    "output": "{\"horoscope\": \"You will soon meet a new friend.\"}"
  }
}
```

- The conversation item type is `function_call_output`
- `item.call_id` is the same ID we got back in the `response.done` event above
- `item.output` is a JSON string containing the results of our function call

Once we have added the conversation item containing our function call results, we again emit the [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) event from the client. This will trigger a model response using the data from the function call.

```json
{
  "type": "response.create"
}
```

<details>
<summary>Return a tool result in Python</summary>

Reuse the connection from the [Python setup](#python-sdk-connection) and the weather flow above. Keep `call_id = event.item.call_id` from the completed `function_call` item. Wait for that response's `response.done`. Replace the illustrative `result` with your function's output, return it once, then request a text response with further tool calls disabled.

Return the result, then request a response

```python
import json

# On an existing gpt-realtime-2.1 connection, use the completed call's call_id.
# 1. Prepare the result of your application's tool.
# Illustrative application data, not a live weather-service reading.
# A production application supplies its authorized weather lookup here.
result = {"temperature": 21}
output = json.dumps(result, separators=(",", ":"))

await connection.conversation.item.create(
    item={
        "type": "function_call_output",
        "call_id": call_id,
        "output": output,
    }
)

# 2. Request a text response after returning the tool result.
await connection.response.create(
    response={"output_modalities": ["text"], "tool_choice": "none"}
)
```


Keep the weather flow's single `async for event in connection:` reader running through the follow-up text response.

</details>

## Error handling

The [`error`](https://developers.openai.com/api/reference/resources/realtime/server-events#error) event is emitted by the server whenever an error condition is encountered on the server during the session. Occasionally, these errors can be traced to a client event that was emitted by your application.

Unlike HTTP requests and responses, where a response is implicitly tied to a request from the client, we need to use an `event_id` property on client events to know when one of them has triggered an error condition on the server. This technique is shown in the code below, where the client attempts to emit an unsupported event type.

```typescript
const event = {
  event_id: "my_awesome_event",
  type: "scooby.dooby.doo",
};

dataChannel.send(JSON.stringify(event));
```


This unsuccessful event sent from the client will emit an error event like the following:

```json
{
  "type": "error",
  "event_id": "event_error_123",
  "error": {
    "type": "invalid_request_error",
    "code": "invalid_value",
    "message": "Invalid value: 'scooby.dooby.doo'.",
    "param": "type",
    "event_id": "my_awesome_event"
  }
}
```

<details>
<summary>Handle an error event in Python</summary>

Add this handler to the event reader from the [Python setup](#python-sdk-connection). Run it when `event.type == "error"`. Compare `event.error.event_id` with the ID on your client event to trace the failed request.

Inspect error details

```python
error = event.error

# Optional fields may be null or absent in the server event.
details = error.to_dict()
for key in ("type", "code", "message", "param", "event_id"):
    value = details.get(key, "undefined")
    print(key, "null" if value is None else value)
```


</details>

## Interruption and Truncation

In many voice applications the user can interrupt the model while it's speaking. By default, VAD detects user speech and cancels the ongoing response when speech starts. The server automatically starts a new response when speech stops. The `turn_detection.interrupt_response` and `turn_detection.create_response` settings control cancellation and response creation separately. However in this scenario you will want the model to know where it was interrupted, so it can continue the conversation naturally (for example if the user says "what was that last thing?"). We call this **truncating** the model's last response, that is, removing the unplayed portion of the model's last response from the conversation.

In WebRTC and SIP connections the server manages a buffer of output audio, and thus knows how much audio has been played at a given moment. The server will automatically truncate unplayed audio when there's a user interruption.

With a WebSocket connection the client manages audio playback, and thus must stop playback and handle truncation. With automatic interruption enabled (`interrupt_response: true`, the default), follow these steps:

1. On `input_audio_buffer.speech_started`, immediately stop playback of the model's audio and discard any queued audio for that item. Record how many milliseconds of that item's audio the user actually heard.
1. Send a [`conversation.item.truncate`](https://developers.openai.com/api/reference/resources/realtime/client-events#conversation.item.truncate) event with the interrupted item's ID, the audio content index, and that played duration as `audio_end_ms`. This removes the unplayed portion from the conversation.
1. When VAD interrupts an in-progress response, the server cancels it and sends `response.done` with `response.status` set to `cancelled`. Use that event to observe completion; don't wait for it before stopping playback or sending the truncation event.

With `interrupt_response: false`, VAD still emits speech events, but the server lets the ongoing response continue. Keep playing its audio until your application decides to interrupt. When it does, send [`response.cancel`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.cancel) if the response is still generating, then stop playback, discard queued audio, and truncate at the played duration as described above. See [Keep VAD, but disable automatic responses](#keep-vad-but-disable-automatic-responses) for manual response control.

Here's an example:

```json
{
  "type": "conversation.item.truncate",
  "item_id": "item_1234",
  "content_index": 0,
  "audio_end_ms": 1500
}
```

This example truncates audio after 1.5 seconds of playback.

What about truncating the transcript as well? The realtime model doesn't have enough information to precisely align transcript and audio, and thus `conversation.item.truncate` will cut the audio at a given place and remove the text transcript for the unplayed portion. This solves the problem of removing unplayed audio but doesn't provide a truncated transcript.

## Push-to-talk

Realtime API defaults to using voice activity detection (VAD), which means model responses will be triggered with audio input. You can also do a push-to-talk interaction by disabling VAD and using an application-level gate to control when audio input is sent to the model, for example holding the space-bar down to capture audio, then triggering a response when it's released. For some apps this works surprisingly well -- it gives the users control over interactions, avoids VAD failures, and it feels snappy because we're not waiting for a VAD timeout.

Implementing push-to-talk looks a bit different on WebSockets and WebRTC. In a Realtime API WebSocket connection all events are sent in the same channel and with the same ordering, while a WebRTC connection has separate channels for audio and control events.

### WebSockets

To implement push-to-talk with a WebSocket connection, you'll want the client to stop audio playback, handle interruptions, and kick off a new response. Here's a more detailed procedure:

1. Turn VAD off by setting `"turn_detection": null` in a [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) event.
1. On push down, start recording audio on the client.
   1. If there is an in-progress response from the model, cancel it by sending a [`response.cancel`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.cancel) event.
   1. If there is ongoing output playback from the model, stop playback immediately and send a `conversation.item.truncate` event to remove any unplayed audio from the conversation.
1. On up, send an [`input_audio_buffer.append`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.append) message with the audio to place new audio into the input buffer.
1. Send an [`input_audio_buffer.commit`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.commit) event, this will commit the audio written to the input buffer and kick off input transcription (if enabled).
1. Then trigger a response with a [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) event.

### WebRTC and SIP

Implementing push-to-talk with WebRTC is similar but the input audio buffer must be explicitly cleared. Here's a procedure:

1. Turn VAD off by setting `"turn_detection": null` in a [`session.update`](https://developers.openai.com/api/reference/resources/realtime/client-events#session.update) event.
1. On push down, send an [`input_audio_buffer.clear`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.clear) event to clear any previous audio input.
   1. If there is an in-progress response from the model, cancel it by sending a [`response.cancel`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.cancel) event.
   1. If there is ongoing output playback from the model, send an [`output_audio_buffer.clear`](https://developers.openai.com/api/reference/resources/realtime/client-events#output_audio_buffer.clear) event to clear out the unplayed audio, this truncates the conversation as well.
1. On up, send an [`input_audio_buffer.commit`](https://developers.openai.com/api/reference/resources/realtime/client-events#input_audio_buffer.commit) event, this will commit the audio written to the input buffer and kick off input transcription (if enabled).
1. Then trigger a response with a [`response.create`](https://developers.openai.com/api/reference/resources/realtime/client-events#response.create) event.