Documentation index: https://learn.microsoft.com/llms.txt

				 Table of contents

				Exit editor mode

			Ask Learn

			Ask Learn

			Reading mode

			Table of contents

			Read in English

			Add

			Add to Plans

			Edit

					Copy Markdown

					Print

						Note

						Access to this page requires authorization. You can try signing in or changing directories.

						Access to this page requires authorization. You can try changing directories.

# How to use the Voice Live API

			Feedback

						Summarize this article for me

The Voice Live API provides a capable WebSocket interface compared to the Azure OpenAI Realtime API.

Unless otherwise noted, the Voice Live API uses the same events as the Azure OpenAI Realtime API. This document provides a reference for the event message properties that are specific to the Voice Live API.

Tip

In most cases, use Voice Live API with WebRTC for real-time audio streaming in client-side applications such as a web application or mobile app. WebRTC is designed for low-latency, real-time audio streaming scenarios.

## Supported models and regions

For supported models, see the Voice Live API overview. For regional availability and separate processing scopes for LLMs, HD voices, and transcription models, see Voice Live region support.

## Authentication

A Microsoft Foundry resource or a Azure Speech in Foundry Tools Services resource is required to use the Voice Live API.

Note

Using Voice Live API is optimized for Microsoft Foundry resources. We recommend using Microsoft Foundry resources for full feature availability and best Microsoft Foundry integration experience.

Azure Speech Services resources don't support Microsoft Foundry Agent Service integration and bring-your-own-model (BYOM).

### WebSocket endpoint

The WebSocket endpoint for the Voice Live API is `wss://.services.ai.azure.com/voice-live/realtime?api-version=2026-04-10` or, for older resources, `wss://.cognitiveservices.azure.com/voice-live/realtime?api-version=2026-04-10`.
The endpoint path is the same for all models, but model availability depends on the resource's region. Select a model with the required `model` query parameter. When using the Agent service, use the `agent_id` and `project_id` parameters instead.

For example, an endpoint for a resource with a custom domain would be `wss://.services.ai.azure.com/voice-live/realtime?api-version=2026-04-10&model=gpt-realtime`

GPT-Live models, such as `gpt-live-1`, use a separate route, `/voice-live/live/sessions`, and the GPT-Live protocol. See Use GPT-Live with the Voice Live API.

### Credentials

The Voice Live API supports two authentication methods:

- Microsoft Entra (recommended): Use token-based authentication for a Microsoft Foundry resource. Apply a retrieved authentication token using a `Bearer` token with the `Authorization` header.

- API key: An `api-key` can be provided in one of two ways:

- Using an `api-key` connection header on the prehandshake connection. This option isn't available in a browser environment.

- Using an `api-key` query string parameter on the request URI. Query string parameters are encrypted when using https/wss.

For the recommended keyless authentication with Microsoft Entra ID, you need to:

-
Assign the `Cognitive Services User` and `Foundry User` role to your user account or a managed identity. You can assign roles in the Azure portal under Access control (IAM) > Add role assignment.

Important

The Foundry RBAC roles were recently renamed. Foundry User, Foundry Owner, Foundry Account Owner, and Foundry Project Manager were previously named Azure AI User, Azure AI Owner, Azure AI Account Owner, and Azure AI Project Manager. You might still see the previous names in some places while the rename rolls out. The role IDs and core permissions are unchanged by the rename.

-
Generate a token using the Azure CLI or Azure SDKs. The token must be generated with the `https://ai.azure.com/.default` scope, or the legacy `https://cognitiveservices.azure.com/.default` scope.

-
Use the token in the `Authorization` header of the WebSocket connection request, with the format `Bearer `.

## Session configuration

Often, the first event sent by the caller on a newly established Voice Live API session is the `session.update` event. This event controls a wide set of input and output behavior, with output and response generation properties then later overridable using the `response.create` event.

Here's an example `session.update` message that configures several aspects of the session, including turn detection, input audio processing, and voice output. Most session parameters are optional and can be omitted if not needed.

```
{
    "instructions": "You are a helpful AI assistant responding in natural, engaging language.",
    "turn_detection": {
        "type": "azure_semantic_vad",
        "silence_duration_ms": 500,
    },
    "input_audio_noise_reduction": {"type": "azure_deep_noise_suppression"},
    "input_audio_echo_cancellation": {"type": "server_echo_cancellation"},
    "voice": {
        "name": "en-US-Ava:DragonHDLatestNeural",
        "type": "azure-standard",
        "temperature": 0.8,
    },
}

```

Important

The `"instructions"` property isn't supported when you're using a custom agent.

The server responds with a `session.updated` event to confirm the session configuration.

## Session Properties

The following sections describe the properties of the `session` object that can be configured in the `session.update` message.

Tip

For comprehensive descriptions of supported events and properties, see the Azure OpenAI Realtime API events reference documentation. This document provides a reference for the event message properties that are enhancements via the Voice Live API.

### Input audio properties

You can use input audio properties to configure the input audio stream.

Property

Type

Required or optional

Description

 | `input_audio_sampling_rate`

 | integer

 | Optional

 | The sampling rate of the input audio.

The supported values are `16000` and `24000`. The default value is `24000`.

 | `input_audio_echo_cancellation`

 | object

 | Optional

 | Enhances the input audio quality by removing the echo from the model's own voice.

Set the `type` property of `input_audio_echo_cancellation` to enable echo cancellation. The supported value for `type` is `server_echo_cancellation`, which is used when the model's voice is played back to the end-user through a speaker, and the microphone picks up the model's own voice.

By default, the service uses its own internal audio as the echo reference, so client-side echo cancellation isn't required. To enable Live-Reference AEC and use the audio your client actually plays back as the reference, set `reference_source` to `client` and `channels` to `2`. For more information, see Live-Reference AEC (acoustic echo cancellation).

 | `input_audio_noise_reduction`

 | object

 | Optional

 | Configures input audio noise suppression. Set `type` to `azure_deep_noise_suppression`, `azure_deep_noise_suppression_headset`, or `azure_personal_noise_suppression`.

For mode selection and configuration examples, see Noise suppression and echo cancellation.

The Azure OpenAI Realtime API uses `near_field` and `far_field` noise-reduction types.

Here's an example of input audio properties in a session object:

```
{
    "input_audio_sampling_rate": 24000,
    "input_audio_noise_reduction": {"type": "azure_deep_noise_suppression"},
    "input_audio_echo_cancellation": {"type": "server_echo_cancellation"},
}

```

#### Noise suppression and echo cancellation

Noise suppression removes environmental noise and unwanted speech from input audio.

Server echo cancellation enhances the input audio quality by removing the echo from the model's own voice. In this way, client-side echo cancellation isn't required. Server echo cancellation is useful when the model's voice is played back to the end-user through a speaker. This process helps avoid the microphone picking up the model's own voice.

Configure echo cancellation independently through `input_audio_echo_cancellation`. Selecting a noise-suppression mode doesn't enable or disable echo cancellation.

Note

This timing assumption applies to the default server reference (`reference_source` set to `server`). The service assumes the client plays response audio as soon as it receives it. If playback is delayed for more than two seconds, echo cancellation quality is impacted. To avoid this limitation, use Live-Reference AEC, where your client supplies the playback reference directly.

##### Choose a noise suppression mode

Choose a mode based on which voices you want to retain:

`type`

Behavior

Use when

 | `azure_deep_noise_suppression`

 | Suppresses background noise and optimizes for speakers closest to the microphone.

 | You need the existing general-purpose noise suppression.

 | `azure_deep_noise_suppression_headset`

 | Preserves the close speaker's voice while suppressing background speech and noise.

 | You want to retain the close speaker's voice in the presence of background speech or noise.

 | `azure_personal_noise_suppression`

 | Uses target-speaker information to retain only that speaker's voice and remove other voices, including voices from other foreground speakers.

 | You need speaker-specific suppression in noisier, more challenging acoustic environments.

Use these modes on supported Voice Live deployments. Noise suppression doesn't guarantee that other speakers are excluded from transcriptions.

Personalized suppression depends on suitable target-speaker information. The `session.updated` event confirms your requested configuration, not whether personalization is active. Speaker targeting isn't an identity-verification mechanism.

##### Configure noise suppression

Send a `session.update` event before streaming audio. To preserve the close speaker's voice while suppressing background speech and noise, configure the headset mode:

```
{
    "type": "session.update",
    "session": {
        "input_audio_noise_reduction": {
            "type": "azure_deep_noise_suppression_headset"
        }
    }
}

```

Reference: RealtimeAzureDeepNoiseSuppressionHeadset.

For noisier, more challenging acoustic environments, use `azure_personal_noise_suppression`:

```
{
    "type": "session.update",
    "session": {
        "input_audio_noise_reduction": {
            "type": "azure_personal_noise_suppression"
        }
    }
}

```

Reference: RealtimeAzurePersonalNoiseSuppression.

#### Live-Reference AEC (acoustic echo cancellation)

By default, server echo cancellation uses the service's own internal audio as the echo reference signal. With Live-Reference AEC, your client supplies the audio it actually plays back as the reference instead. Echo cancellation remains in the service. It uses the client-provided reference to reflect the real playback path, including device output, volume, and any client-side resampling or mixing.

Use Live-Reference AEC when the audio the end-user hears differs from the raw model output. For example, use it when your client processes or mixes audio before playback, or when device output introduces echo that the internal reference doesn't capture. This scenario is common in client-side playback paths, such as a web or mobile app.

To enable Live-Reference AEC:

- Set `input_audio_format` to `pcm16`.

- In `input_audio_echo_cancellation`, set `reference_source` to `client` and `channels` to `2`.

- Send interleaved stereo PCM16 audio. Channel 0 contains microphone audio, and channel 1 contains playback reference audio. For each sample pair, send the microphone sample first, followed by the corresponding playback reference sample.

Only the following `reference_source` and `channels` combinations are supported:

`reference_source`

`channels`

Behavior

 | `server`

 | `1`

 | Default. The service uses its internal audio as the echo reference.

 | `client`

 | `2`

 | Live-Reference AEC. The service uses the playback reference audio sent by your client.

You can't change `reference_source`, `channels`, `input_audio_format`, or `input_audio_sampling_rate` during a session.

Live-Reference AEC is available starting with API version `2026-07-15`.

Here's an example that enables Live-Reference AEC:

```
{
    "type": "session.update",
    "session": {
        "input_audio_format": "pcm16",
        "input_audio_echo_cancellation": {
            "type": "server_echo_cancellation",
            "reference_source": "client",
            "channels": 2
        }
    }
}

```

For a working browser example that captures two-channel audio (microphone plus playback reference) and streams it to the service, see the Live-Reference AEC sample.

## Conversational enhancements

The Voice Live API offers conversational enhancements to provide robustness to the natural end-user conversation flow.

### Turn Detection Parameters

Turn detection is the process of detecting when the end-user started or stopped speaking. The Voice Live API builds on the Azure OpenAI Realtime API `turn_detection` property to configure turn detection. The `azure_semantic_vad` and `azure_multilingual_semantic_vad` types are key differentiators between the Voice Live API and the Azure OpenAI Realtime API.

Property

Type

Required or optional

Description

 | `type`

 | string

 | Optional

 | The type of turn detection system to use. Type `server_vad` detects start and end of speech based on audio volume.

Type `semantic_vad` uses a semantic classifier to detect when the user has finished speaking, based on the words they have uttered. This type can only be used with the gpt-realtime and gpt-realtime-mini models.

Type `azure_semantic_vad` and `azure_semantic_vad_multilingual` also detect start and end of speech based on semantic meaning and can be used with all models. Further Azure semantic voice activity detection (VAD) can also improve turn detection by removing filler words to reduce the false alarm rate of barge-in.

The default value is `server_vad`.

 | `threshold`

 | float

 | Optional

 | Activation threshold in the range `[0.01, 1.0)`. A higher threshold requires a higher confidence signal of the user trying to speak (default: 0.5). Available with types `server_vad`, `azure_semantic_vad`, and `azure_semantic_vad_multilingual`.

 | `prefix_padding_ms`

 | integer

 | Optional

 | The amount of audio, measured in milliseconds, to include before the start of speech detection signal. Starting with API version `2026-04-10`, the default is 400 for `server_vad` and 420 for `azure_semantic_vad` and `azure_semantic_vad_multilingual`. For earlier API versions, the default is 300 for all types.

 | `speech_duration_ms`

 | integer

 | Optional

 | The duration of user's speech audio, measured in milliseconds, required to start detection. The default value is 200 ms for `server_vad` and 80 ms for `azure_semantic_vad` and `azure_semantic_vad_multilingual`.

 | `silence_duration_ms`

 | integer

 | Optional

 | The duration of user's silence, measured in milliseconds, to detect the end of speech (default: 500).

 | `remove_filler_words`

 | boolean

 | Optional

 | Determines whether to remove filler words to reduce the false alarm rate of barge-in.
To enable it the property must be set to `true`. The detected filler words in English are `['ah', 'umm', 'mm', 'uh', 'huh', 'oh', 'yeah', 'hmm']`. The service ignores these words when there's an ongoing response. Remove filler words feature assumes the client plays response audio as soon as it receives them.
The default value is `false`.

 | `languages`

 | string[]

 | Optional

 | Language will be used to improve the `remove_filler_words` accuracy by reducing the applied languages (default: none). The type `azure_semantic_vad` primarily supports English. Type `azure_semantic_vad_multilingual` is also available to support a wider variety of languages: English, Spanish, French, Italian, German (DE), Japanese, Portuguese, Chinese, Korean, Hindi. Other languages will be ignored. Available with types `azure_semantic_vad` and `azure_semantic_vad_multilingual`.

 | `create_response`

 | boolean

 | Optional

 | Enable or disable whether a response is generated (default: true).

 | `eagerness`

 | string

 | Optional

 | This is a way to control how eager the model is to interrupt the user, tuning the maximum wait timeout. Only available with type `semantic_vad`. In transcription mode, even if the model doesn't reply, it affects how the audio is chunked.
The following values are allowed:
- `auto` (default) is equivalent to `medium`,
- `low` will let the user take their time to speak,
- `high` will chunk the audio as soon as possible.

If you want the model to respond more often in conversation mode, or to return transcription events faster in transcription mode, you can set eagerness to `high`.
On the other hand, if you want to let the user speak uninterrupted in conversation mode, or if you would like larger transcript chunks in transcription mode, you can set eagerness to `low`.

 | `interrupt_response`

 | boolean

 | Optional

 | Enable or disable barge-in interruption (default: true). Only available with type `azure_semantic_vad` and `azure_semantic_vad_multilingual`.

 | `auto_truncate`

 | boolean

 | Optional

 | Auto-truncate on interruption (default: false).

## Audio input transcription

For a Voice Live conversation, set `input_audio_transcription.model` in dated API versions or `audio.input.transcription.model` in `api-version=v1`. The available transcription models depend on your chat model and configuration.

Transcription model

Compatible chat models

Description

 | `azure-speech`

 | All chat models and agents

 | Azure speech to text. Automatically active with non-multimodal models. Supports phrase list and custom speech.

 | `azure-speech-streaming`

 | All chat models and agents

 | Streaming Azure speech to text. Requires `language`. Supports phrase list and custom speech.

 | `azure-llm-speech`

 | All chat models and agents1

 | Azure LLM Speech enhanced transcription. Supports phrase list. Doesn't support custom speech.

 | `azure-transcribe-streaming` (preview)

 | All chat models and agents1

 | Azure Transcribe Streaming multilingual transcription with automatic language detection. Omit `language`. Supports phrase list and profanity filter. The earlier name `azure-llm-speech-streaming` is still accepted.

 | `mai-transcribe`

 | Supported chat models and agent configurations

 | Alias that currently selects `mai-transcribe-2`. Up to 200 phrase list entries.

 | `mai-transcribe-2`

 | Supported chat models and agent configurations

 | Selects MAI Transcribe 2. Up to 200 phrase list entries.

 | `mai-transcribe-2.5` (preview)

 | Supported chat models and agent configurations

 | Selects MAI Transcribe 2.5. Up to 10,000 phrase list entries.

 | `mai-transcribe-2-streaming` (preview)

 | All chat models and agents1

 | Streaming MAI Transcribe. Returns transcript deltas while the user speaks.

 | `gpt-realtime-whisper`

 | GPT real-time models

 | Streaming OpenAI transcription model. Doesn't support `prompt`.

 | `gpt-live-transcribe`

 | GPT real-time models

 | Streaming OpenAI transcription model.

 | `gpt-transcribe`

 | GPT real-time models

 | OpenAI transcription model.

1 Not available in every region. For `azure-transcribe-streaming` and `mai-transcribe-2-streaming`, see Speech feature availability and processing scope.

GPT real-time models are `gpt-realtime`, `gpt-realtime-mini`, `gpt-realtime-1.5`, `gpt-realtime-2.1`, and `gpt-realtime-2.1-mini`, including their data zone and regional versions.

To transcribe audio without a chat model or agent, use a transcription session. See Transcribe audio with Voice Live.

For supported languages per model, see Voice Live API supported languages and MAI-Transcribe-2-Streaming language support.

### Azure speech to text

Azure speech to text is automatically active when you're using a non-multimodal model. You can explicitly configure it by setting `model` to `azure-speech`:

```
{
    "session": {
        "input_audio_transcription": {
            "model": "azure-speech",
            "language": "en"
        }
    }
}

```

For speech input customization options such as phrase list and custom speech, see How to customize Voice Live input and output.

### MAI Transcribe

MAI Transcribe is an alternative to `azure-speech`. Support depends on your chat model and, for voice agents, the agent protocol.

Phrase list limits are up to 200 entries for `mai-transcribe-2` and 10,000 for `mai-transcribe-2.5` (preview).

For more than 200 entries, select `mai-transcribe-2.5` explicitly. The `mai-transcribe` alias currently selects `mai-transcribe-2`, not `mai-transcribe-2.5`.

To help these REST models recognize names or specialized terms, pass an array of words or phrases in `session.update`:

- For dated API versions, set `input_audio_transcription.phrase_list`.

- For `api-version=v1` conversations, set `audio.input.transcription.phrase_list`.

- For standalone transcription (`api-version=v1&intent=transcription`), set `audio.input.transcription.keywords` instead.

Voice Live trims leading and trailing whitespace and removes blank entries before counting. Each remaining entry can contain up to 50 characters and can't contain a comma. A multiword phrase counts once, so `["Contoso Aurora", "SKU 4471"]` counts as two entries.

For a Foundry voice agent, see Set phrase hints for MAI Transcribe.

Check the Microsoft model retirement schedule for retirement dates and replacement models.

The following `session.update` example uses the `mai-transcribe` alias with a dated API version:

```
{
  "type": "session.update",
  "session": {
    "input_audio_transcription": {
      "model": "mai-transcribe"
    },
    "modalities": ["text", "audio"],
    "instructions": "You are a helpful assistant.",
    "turn_detection": {
      "type": "azure_semantic_vad_multilingual"
    }
  }
}

```

The following example shows the same configuration with the Voice Live SDK for Python:

```
from azure.ai.voicelive.aio import connect
from azure.ai.voicelive.models import (
    AudioInputTranscriptionOptions,
    AzureSemanticVadMultilingual,
    AzureStandardVoice,
    Modality,
    RequestSession,
)
from azure.identity.aio import DefaultAzureCredential

async with connect(
    endpoint="https://.services.ai.azure.com/",
    credential=DefaultAzureCredential(),
    model="gpt-4.1",
) as conn:
    await conn.session.update(
        session=RequestSession(
            input_audio_transcription=AudioInputTranscriptionOptions(
                model="mai-transcribe",
            ),
            voice=AzureStandardVoice(name="en-US-AvaNeural"),
            modalities=[Modality.TEXT, Modality.AUDIO],
            instructions="You are a helpful assistant.",
            turn_detection=AzureSemanticVadMultilingual(),
        )
    )

```

Note

For production applications, use `DefaultAzureCredential` from `azure.identity` for keyless authentication. You can also use `AzureKeyCredential` from `azure.core.credentials` with an API key. For complete SDK examples in C#, JavaScript, and Java, see the Voice Live quickstart.

### OpenAI transcription models

When you use a GPT real-time model, you can use the OpenAI transcription models `gpt-realtime-whisper`, `gpt-live-transcribe`, or `gpt-transcribe`. The `gpt-live-transcribe` and `gpt-transcribe` models support an optional `prompt` parameter to guide transcription:

```
{
    "session": {
        "input_audio_transcription": {
            "model": "gpt-live-transcribe",
            "language": "en",
            "prompt": "Expected terminology: Azure, Foundry, WebSocket"
        }
    }
}

```

## Audio output through Azure text to speech

You can use the `voice` parameter to specify a standard or custom voice. The voice is used for audio output.

Voice Live provides standard HD voices in all supported resource regions, including regions without local HD voice support in standalone Azure Speech. Voice Live routes HD voice synthesis to a supported speech region. See Speech feature availability and processing scope.

The `voice` object has the following properties:

Property

Type

Required or optional

Description

 | `name`

 | string

 | Required

 | Specifies the name of the voice. For example, `en-US-AvaMultilingualNeural`.

 | `type`

 | string

 | Required

 | Configuration of the type of Azure voice between `azure-standard` and `azure-custom`.

 | `temperature`

 | number

 | Optional

 | Specifies temperature applicable to Azure HD voices. Higher values provide higher levels of variability in intonation, prosody, etc.

See How to customize Voice Live input and output to learn more about speech output customization configuration.

### Azure standard voices

#### MAI-Voice-2-Flash (Preview)

MAI-Voice-2-Flash is an ultra-fast, low-latency, high-fidelity expressive TTS model that's optimized for real-time responsiveness in Voice Live.
Here's an example for a MAI-Voice-2-Flash voice:

```
{
 "voice": {
   "name": "en-US-Harper:MAI-Voice-2-Flash",
   "type": "azure-standard"
 }
}

```

For the full list of MAI-Voice-2-Flash voices, see MAI voices.

#### Azure Neural Voice

Here's a partial message example for a standard (`azure-standard`) voice:

```
{
  "voice": {
    "name": "en-US-AvaMultilingualNeural",
    "type": "azure-standard"
  }
}

```

For the full list of standard voices, see Language and voice support for the Speech service.

### Azure high definition (HD) voices

Here's an example `session.update` message for a standard high definition (HD) voice:

```
{
  "voice": {
    "name": "en-US-Ava:DragonHDLatestNeural",
    "type": "azure-standard",
    "temperature": 0.8 // optional
  }
}

```

For the full list of high definition (HD) voices, see high definition (HD) voices documentation.

Note

High definition voices are currently supported in the following regions only: southeastasia, centralindia, swedencentral, westeurope, eastus, eastus2, westus2

### Speaking rate

Use the `rate` string property to adjust the speaking speed for any standard Azure text to speech voices and custom voices.

The rate value should range from 0.5 to 1.5, with higher values indicating faster speeds.

```
{
  "voice": {
    "name": "en-US-Ava:DragonHDLatestNeural",
    "type": "azure-standard",
    "temperature": 0.8, // optional
    "rate": "1.2"
  }
}

```

### Audio timestamps

When you use Azure voices, and `output_audio_timestamp_types` is configured, the service returns the `response.audio_timestamp.delta` in the response, and `response.audio_timestamp.done` when the all timestamps message are returned.

To configure the audio timestamps, you can set the `output_audio_timestamp_types` in the session.update message.

```
{
    "session": {
        "output_audio_timestamp_types": ["word"]
    }
}

```

Service returns the audio timestamps in the response when the audio is generated.

```
{
    "event_id": "",
    "type": "response.audio_timestamp.delta",
    "response_id": "",
    "item_id": "",
    "output_index": 0,
    "content_index": 0,
    "audio_offset_ms": 490,
    "audio_duration_ms": 387,
    "text": "end",
    "timestamp_type": "word"
}

```

And a `response.audio_timestamp.done` message is sent when all timestamps are returned.

```
{
    "event_id": "",
    "type": "response.audio_timestamp.done",
    "response_id": "",
    "item_id": "",
}

```

### Viseme

A viseme is the visual description of a phoneme in spoken language. It defines the position of the face and mouth while a person is speaking.

You can use Azure standard voice or Azure custom voice with `animation.outputs` set to `{"viseme_id"}`. The service returns the `response.animation_viseme.delta` in the response and `response.animation_viseme.done` when all viseme messages are returned.

Tip

For more information about viseme via Speech Synthesis Markup Language (SSML), see viseme element documentation.

To configure the viseme, you can set the `animation.outputs` in the `session.update` message. The `animation.outputs` parameter is optional. It configures which animation outputs should be returned. Currently, it only supports `viseme_id`.

```
{
  "type": "session.update",
  "event_id": "your-session-id",
  "session": {
    "voice": {
      "name": "en-US-AvaNeural",
      "type": "azure-standard",
    },
    "modalities": ["text", "audio"],
    "instructions": "You are a helpful AI assistant responding in natural, engaging language.",
    "turn_detection": {
        "type": "server_vad"
    },
    "output_audio_timestamp_types": ["word"], // optional
    "animation": {
        "outputs": ["viseme_id"], // optional
    },
  }
}

```

The `output_audio_timestamp_types` parameter is optional. It configures which audio timestamps should be returned for generated audio. Currently, it only supports `word`.

The service returns the viseme alignment in the response when the audio is generated.

```
{
    "event_id": "",
    "type": "response.animation_viseme.delta",
    "response_id": "",
    "item_id": "",
    "output_index": 0,
    "content_index": 0,
    "audio_offset_ms": 455,
    "viseme_id": 20
}

```

And a `response.animation_viseme.done` message is sent when all viseme messages are returned.

```
{
    "event_id": "",
    "type": "response.animation_viseme.done",
    "response_id": "",
    "item_id": "",
}

```

## azure-realtime model

The `azure-realtime` model is a dedicated real-time model that uses a curated set of native voices designed for natural-sounding real-time speech output.

Note

The `azure-realtime` model requires API version `2026-01-01-preview` or later.

### Voice configuration

Specify the voice as a structured object with `type` set to `azure-realtime-native` and `name` set to one of the supported voice names:

```
{
  "type": "session.update",
  "session": {
    "voice": {
      "type": "azure-realtime-native",
      "name": "ava"
    },
    "modalities": ["text", "audio"],
    "instructions": "You are a helpful assistant."
  }
}

```

### Supported voices

The following `azure-realtime-native` voice names are supported:

Voice name

Description

Locale

Voice Detail

 | `aarti`

 | Azure Speech native voice

 | en-IN

 | Warm, rich Indian-accented English female voice with a dark, inviting tone. Best for premium support, guided learning, and trusted brand experiences.

 | `alvaro`

 | Azure Speech native voice

 | es-ES

 | Confident, animated Spanish male voice with strong presence. Best for sales, promotions, and assertive service communication.

 | `andrew`

 | Azure Speech native voice

 | en-US

 | Textured, relaxed, trustworthy US male voice designed for low-pressure chat.

 | `antonio`

 | Azure Speech native voice

 | pt-BR

 | Bright, upbeat Brazilian Portuguese male voice with strong enthusiasm. Best for campaigns, product intros, and energetic customer engagement.

 | `ava`

 | Azure Speech native voice (default)

 | en-US

 | Bright, confident, high-energy US voice. Best for product demos, customer support, and polished branded experiences.

 | `clara`

 | Azure Speech native voice

 | en-CA

 | Clear, versatile Canadian voice with broad usability. Best for general-purpose assistants, education, and customer support.

 | `dalia`

 | Azure Speech native voice

 | es-MX

 | Bright, upbeat Mexican Spanish female voice with warm energy. Best for retail, customer engagement, and lively assistant experiences.

 | `denise`

 | Azure Speech native voice

 | fr-FR

 | Bright, engaging French female voice that keeps attention high. Best for lively customer engagement and onboarding.

 | `diego`

 | Azure Speech native voice

 | it-IT

 | Animated, upbeat Italian male voice full of energy. Best for lively conversations, promotions, and entertainment-focused experiences.

 | `diya`

 | Azure Speech native voice

 | hi-IN

 | Crisp, clear bilingual Hindi and Indian-accented English female voice. Best for troubleshooting, issue resolution, and multilingual support.

 | `elsa`

 | Azure Speech native voice

 | it-IT

 | Confident, crisp Italian female voice with clear delivery. Best for service guidance, explainers, and professional support.

 | `emma`

 | Azure Speech native voice

 | en-US

 | Warm, conversational, mid-pitch US female voice with a dynamic conversational style. Best for routine service help, onboarding, and fast-moving support flows.

 | `florian`

 | Azure Speech native voice

 | de-DE

 | Warm, cheerful German male voice with strong clarity and versatility. Best for explainers, education, and approachable support.

 | `francisca`

 | Azure Speech native voice

 | pt-BR

 | Cheerful, crisp Brazilian Portuguese female voice with positive clarity. Best for support, onboarding, and service messaging.

 | `hyunsu`

 | Azure Speech native voice

 | ko-KR

 | Rich, resonant Korean male voice with steady professionalism. Best for formal guidance, explainers, and trusted information delivery.

 | `jorge`

 | Azure Speech native voice

 | es-MX

 | Deep, confident Mexican Spanish male voice with authority and assurance. Best for announcements, logistics, and trust-focused support.

 | `keita`

 | Azure Speech native voice

 | ja-JP

 | Casual, engaging Japanese male voice with a relaxed but lively feel. Best for chat-based assistants and informal service interactions.

 | `liam`

 | Azure Speech native voice

 | en-CA

 | Young Canadian male voice with an enthusiastic, articulate delivery. Best for tech content, tutorials, and educational products.

 | `meera`

 | Azure Speech native voice

 | hi-IN

 | Calm, warm bilingual Hindi and Indian-accented English female voice with a soothing presence. Best for wellness, care, hospitality, and reflective guidance.

 | `nanami`

 | Azure Speech native voice

 | ja-JP

 | Bright, cheerful Japanese female voice with an uplifting tone. Best for welcome messages, retail, and friendly lifestyle experiences.

 | `natasha`

 | Azure Speech native voice

 | en-AU

 | Clear, versatile Australian female voice that adapts easily across use cases. Best for general assistants, support, and instructional content.

 | `niwat`

 | Azure Speech native voice

 | th-TH

 | Confident Thai male voice with smooth, measured professionalism. Best for corporate presentations, podcasts, and formal service messaging.

 | `premwadee`

 | Azure Speech native voice

 | th-TH

 | Young Thai female voice with a formal, professional tone. Best for announcements, training, and structured communication.

 | `rayn`

 | Azure Speech native voice

 | en-GB

 | Straightforward British male voice with an efficient, neutral style. Best for transactional support, enterprise tools, and service updates.

 | `remy`

 | Azure Speech native voice

 | fr-FR

 | Cheerful French male voice with an uplifting, conversational tone. Best for chat, retail, and light branded storytelling.

 | `seraphina`

 | Azure Speech native voice

 | de-DE

 | Casually charming German female voice with a relaxed, engaging style. Best for audiobooks, casual chat, and lifestyle content.

 | `sonia`

 | Azure Speech native voice

 | en-GB

 | Gentle, soft British female voice with a calm, soothing presence. Best for premium support, wellness, and thoughtful onboarding.

 | `sunhi`

 | Azure Speech native voice

 | ko-KR

 | Calm, soothing Korean female voice with dark warmth and measured pacing. Best for wellness, hospitality, and reassuring guidance.

 | `sylvie`

 | Azure Speech native voice

 | fr-CA

 | Calm, soothing Canadian French female voice with steady professionalism. Best for announcements, support, and trusted public-facing communication.

 | `thierry`

 | Azure Speech native voice

 | fr-CA

 | Calm Canadian French male voice with a dark, warm timbre. Best for premium narration, wellness, and thoughtful brand experiences.

 | `william`

 | Azure Speech native voice

 | en-AU

 | Calm Australian male voice with warm depth and reassuring confidence. Best for onboarding, support, and premium narration.

 | `xiaoxiao`

 | Azure Speech native voice

 | zh-CN

 | Sweet, soft, welcoming Mandarin female voice with rich emotional range. Best for hospitality, premium care, and warm customer-facing experiences.

 | `ximena`

 | Azure Speech native voice

 | es-ES

 | Crisp, cheerful Spanish female voice with clear positivity. Best for hospitality, support, and guided shopping.

 | `yunxi`

 | Azure Speech native voice

 | zh-CN

 | Lively Mandarin male voice with vivid, expressive emotion. Best for storytelling, engaging assistants, and interactive education.

If you don't specify a voice, `ava` is used by default. The default appears in both the `session.created` response and subsequent `session.updated` responses.

## microsoft-realtime-flash-1 model (preview)

The `microsoft-realtime-flash-1` model (preview) is a cost-efficient speech-to-speech model in the Voice Live Lite tier designed for conversational and tool-calling scenarios such as customer support, appointment scheduling, and routine service requests. It processes audio and text input directly and generates spoken output through Azure text to speech voices.

### Voice and session configuration

Configure `voice` with an Azure text to speech voice type (`azure-standard`, `azure-custom`, or `azure-personal`). OpenAI (`openai`) and `azure-realtime-native` voice types aren't supported.

```
{
  "type": "session.update",
  "session": {
    "voice": {
      "type": "azure-standard",
      "name": "en-US-Ava:DragonHDLatestNeural"
    },
    "modalities": ["text", "audio"],
    "turn_detection": {
      "type": "azure_semantic_vad_multilingual"
    },
    "input_audio_transcription": {
      "model": "azure-speech"
    },
    "instructions": "You are a helpful assistant."
  }
}

```

Image input isn't supported with `microsoft-realtime-flash-1`.

## Azure text to speech avatar

Text to speech avatar converts text into a digital video of a photorealistic human (either a standard avatar or a custom text to speech avatar) speaking with a natural-sounding voice.

You can use the `avatar` parameter to specify a standard or custom avatar. The avatar is synchronized with the audio output.

An `avatar` parameter can be specified to enable avatar output that is synchronized with the audio output:

```
{
  "session": {
    "avatar": {
      "character": "lisa",
      "style": "casual-sitting",
      "customized": false,
      "ice_servers": [
        {
          "urls": ["REDACTED"],
          "username": "",
          "credential": ""
        }
      ],
      "video": {
        "bitrate": 2000000,
        "codec": "h264",
        "crop": {
          "top_left": [560, 0],
          "bottom_right": [1360, 1080],
        },
        "resolution": {
          "width": 1080,
          "height": 1920,
        },
        "background": {
          "color": "#00FF00FF"
          // "image_url": "https://example.com/example.jpg"
        }
      }
    }
  }
}

```

Note

The `vasa-2` photo avatar base model doesn't support `video.background` settings (`color` and `image_url`).

The `ice_servers` field is optional. If you don't specify it, the service returns the server-specific ICE servers in `session.updated` response. And you need to use the server-specific ICE servers to generate the local ICE candidates.

Send the client SDP after ICE candidates are gathered.

```
{
    "type": "session.avatar.connect",
    "client_sdp": "your-client-sdp"
}

```

And the service responds with the server SDP.

```
{
    "type": "session.avatar.connecting",
    "server_sdp": "your-server-sdp"
}

```

Then you can connect the avatar with the server SDP.

Refer to this sample code use avatar in Voice live API for more details.

### Use a photo avatar

A photo avatar generates a talking-head video from a single image. Voice Live supports both standard photo avatars (provided by Microsoft) and custom photo avatars (created from your own image). To use a photo avatar, set `type` to `photo-avatar` and `model` to the base model that drives it (`vasa-1` or `vasa-2`). For a standard photo avatar, set `character` to the photo avatar character name (for the list, see Photo avatars). For a custom photo avatar, set `character` to your custom photo avatar name and set `customized` to `true`.

Note

`vasa-2` is in preview and supports only the characters listed for it in Supported standard avatars.

A standard photo avatar generates a talking-head video from a single photo, and the expected source photo resolution is 512x512.

Before you can use a custom photo avatar, you need to create it. Creating a custom photo avatar requires a photo of the subject along with about one minute of consent audio, which is used to better match the voice to the avatar. This requirement is separate from the Voice Live session configuration shown here. For more information, see Create a custom photo avatar.

Use the optional `scene` object to adjust the avatar's zoom, position, rotation, and movement amplitude. For the meaning and ranges of each scene field, see Set avatar scene for photo avatar.

Here's an example `avatar` object for a standard photo avatar:

```
{
  "session": {
    "avatar": {
      "type": "photo-avatar",
      "model": "vasa-1",
      "character": "anika",
      "video": {
        "codec": "h264",
        "resolution": {
          "width": 1920,
          "height": 1080
        }
      },
      "scene": {
        "zoom": 1.0,
        "position_x": 0.0,
        "position_y": 0.0,
        "rotation_x": 0.0,
        "rotation_y": 0.0,
        "rotation_z": 0.0,
        "amplitude": 0.6
      }
    }
  }
}

```

To use a custom photo avatar, set `character` to your custom photo avatar name and set `customized` to `true`:

```
{
  "session": {
    "avatar": {
      "type": "photo-avatar",
      "model": "vasa-1",
      "character": "your-custom-photo-avatar-name",
      "customized": true
    }
  }
}

```

Note

Azure text to speech avatar is currently supported in limited regions. For the current list of supported regions, see the Speech service regions table.

## Related content

- Try out the Voice Live API quickstart

- See the Voice Live API reference

## Feedback

					Was this page helpful?

						Yes

						No

							No

								Need help with this topic?

								Want to try using Ask Learn to clarify or guide you through this topic?

			Ask Learn

			Ask Learn

				 Suggest a fix?

##
				Additional resources

-

				Last updated on
		2026-12-24
