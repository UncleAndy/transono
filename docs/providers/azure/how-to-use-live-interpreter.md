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

# How to use Live Interpreter

			Feedback

						Summarize this article for me

Use Live Interpreter in Azure Speech in Foundry Tools for real-time speech-to-speech translation with automatic language identification. This article provides the Live Interpreter configuration and sample code for each Speech SDK language.

## Prerequisites

- A Speech resource. Complete the speech translation quickstart.

- The Speech SDK for your programming language. Follow the shared SDK setup, resource configuration, and audio input guidance in How to recognize and translate speech.

- For the personal voice samples, apply for personal voice access.

- A resource in a region that supports Live Interpreter. See the Speech service regions table.

Reference documentation | Package (PyPi) | Additional samples on GitHub

## Use Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use your personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to a WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

Python doesn't expose a `FromOpenRange` method. Instead, create
`AutoDetectSourceLanguageConfig` without specifying any source languages to
enable open-range language detection.

```
import os

import azure.cognitiveservices.speech as speechsdk

speech_key = os.environ["SPEECH_KEY"]
endpoint = os.environ["SPEECH_ENDPOINT"]

translation_config = speechsdk.translation.SpeechTranslationConfig(
    subscription=speech_key,
    endpoint=endpoint,
)
translation_config.add_target_language("zh-Hans")
translation_config.voice_name = "personal-voice"

# An empty configuration enables open-range language detection.
auto_detect_config = (
    speechsdk.languageconfig.AutoDetectSourceLanguageConfig()
)

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

```
import os
import threading

import azure.cognitiveservices.speech as speechsdk

def main():
    speech_key = os.environ["SPEECH_KEY"]
    endpoint = os.environ["SPEECH_ENDPOINT"]
    audio_file = os.environ["LIVE_INTERPRETER_AUDIO_FILE"]
    target_language = "zh-Hans"

    translation_config = speechsdk.translation.SpeechTranslationConfig(
        subscription=speech_key,
        endpoint=endpoint,
    )
    translation_config.add_target_language(target_language)
    translation_config.voice_name = "personal-voice"

    # An empty configuration enables open-range language detection.
    auto_detect_config = (
        speechsdk.languageconfig.AutoDetectSourceLanguageConfig()
    )
    audio_config = speechsdk.audio.AudioConfig(filename=audio_file)
    recognizer = speechsdk.translation.TranslationRecognizer(
        translation_config=translation_config,
        auto_detect_source_language_config=auto_detect_config,
        audio_config=audio_config,
    )

    recognition_stopped = threading.Event()
    failures = []
    audio_index = 0

    def recognizing(event):
        source_language = event.result.properties.get(
            speechsdk.PropertyId
            .SpeechServiceConnection_AutoDetectSourceLanguageResult
        )
        print(
            f"RECOGNIZING in '{source_language}': "
            f"{event.result.text}"
        )
        for language, translation in event.result.translations.items():
            print(f"    TRANSLATING into '{language}': {translation}")

    def recognized(event):
        if event.result.reason == speechsdk.ResultReason.TranslatedSpeech:
            source_language = event.result.properties.get(
                speechsdk.PropertyId
                .SpeechServiceConnection_AutoDetectSourceLanguageResult
            )
            print(
                f"RECOGNIZED in '{source_language}': "
                f"{event.result.text}"
            )
            for language, translation in (
                event.result.translations.items()
            ):
                print(
                    f"    TRANSLATED into '{language}': {translation}"
                )
        elif event.result.reason == speechsdk.ResultReason.NoMatch:
            print("NOMATCH: Speech couldn't be recognized.")

    def synthesizing(event):
        nonlocal audio_index
        audio = event.result.audio
        print(f"Audio synthesized: {len(audio)} byte(s)")
        if not audio:
            return

        audio_index += 1
        output_file = f"translation-{audio_index}.wav"
        try:
            with open(output_file, "wb") as output:
                output.write(audio)
        except OSError as error:
            failures.append(
                f"Couldn't write {output_file}: {error}"
            )
            recognition_stopped.set()

    def canceled(event):
        print(f"CANCELED: Reason={event.reason}")
        if event.reason == speechsdk.CancellationReason.Error:
            message = (
                f"CANCELED: ErrorCode={event.error_code}, "
                f"ErrorDetails={event.error_details}"
            )
            print(message)
            failures.append(message)
        recognition_stopped.set()

    def session_stopped(event):
        print("Session stopped.")
        recognition_stopped.set()

    recognizer.recognizing.connect(recognizing)
    recognizer.recognized.connect(recognized)
    recognizer.synthesizing.connect(synthesizing)
    recognizer.canceled.connect(canceled)
    recognizer.session_stopped.connect(session_stopped)

    print("Start translation...")
    recognizer.start_continuous_recognition_async().get()
    recognition_stopped.wait()
    recognizer.stop_continuous_recognition_async().get()

    if failures:
        raise RuntimeError(failures[0])

if __name__ == "__main__":
    main()

```

Reference: `AudioConfig`, `AutoDetectSourceLanguageConfig`, and `TranslationRecognizer`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
import os

import azure.cognitiveservices.speech as speechsdk

speech_key = os.environ["SPEECH_KEY"]
endpoint = os.environ["SPEECH_ENDPOINT"]

translation_config = speechsdk.translation.SpeechTranslationConfig(
    subscription=speech_key,
    endpoint=endpoint,
)
translation_config.add_target_language("fr")
translation_config.voice_name = "personal-voice"

auto_detect_config = (
    speechsdk.languageconfig.AutoDetectSourceLanguageConfig()
)

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
import os

import azure.cognitiveservices.speech as speechsdk

speech_key = os.environ["SPEECH_KEY"]
endpoint = os.environ["SPEECH_ENDPOINT"]

translation_config = speechsdk.translation.SpeechTranslationConfig(
    subscription=speech_key,
    endpoint=endpoint,
)
translation_config.add_target_language("fr")
# Omit translation_config.voice_name for text-only output.

auto_detect_config = (
    speechsdk.languageconfig.AutoDetectSourceLanguageConfig()
)

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Package (NuGet) | Additional samples on GitHub

## Using Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language and delivers low latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use your personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

After personal voice access permission is granted, you can enable Live Interpreter with the following code:

```
// Replace YourResourceName with your Speech resource name
var v2EndpointInString = "wss://YourResourceName.cognitiveservices.azure.com/stt/speech/universal/v2";
var v2EndpointUrl = new Uri(v2EndpointInString);

// Replace YourSubscriptionKey with your Speech resource key
var speechTranslationConfig = SpeechTranslationConfig.FromEndpoint(v2EndpointUrl, "YourSubscriptionKey");

// Translation target language and enable personal voice
speechTranslationConfig.AddTargetLanguage("fr");
speechTranslationConfig.VoiceName = "personal-voice";

// You don't need to define any candidate languages to detect.
var autoDetectSourceLanguageConfig = AutoDetectSourceLanguageConfig.FromOpenRange();

```

Below is a more detailed example:

```
using Microsoft.CognitiveServices.Speech;
using Microsoft.CognitiveServices.Speech.Audio;
using Microsoft.CognitiveServices.Speech.Translation;
using NAudio.Wave;
using Newtonsoft.Json;
using Newtonsoft.Json.Linq;
using System;
using System.Collections.Concurrent;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.Json;
using System.Threading;
using System.Threading.Tasks;
using System.Xml.Linq;

namespace LiveInterpreterDemo
{
    class Program
    {
        public static async Task LiveInterpreterDemoAsync()
        {
            // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            // NOTICE!!!, set your test file here
            // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            string audioFile = "";

            string locale = "zh-CN";
            Console.WriteLine("Start testing for " + audioFile);
            Console.WriteLine("Test file " + audioFile);
            Console.WriteLine("Target locale " + locale);

            // Make sure the output in terminal can be displayed normally, not necessary if you do not want to print result in terminal
            Console.OutputEncoding = Encoding.UTF8;

            // When you use Multilingual Translation with language identification,
            // you don't need to define any candidate languages to detect, but you must set a v2 endpoint and use
            // SpeechTranslationConfig.FromEndpoint() to create the SpeechTranslationConfig object.

            // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            // NOTICE!!!, set your region and key here
            // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
            var speechTranslationConfig = SpeechTranslationConfig.FromEndpoint(new Uri("https://YourResourceName.cognitiveservices.azure.com/stt/speech/universal/v2"), "");
            speechTranslationConfig.AddTargetLanguage(locale);
            speechTranslationConfig.VoiceName = "personal-voice";

            // You don't need to define any candidate languages to detect.
            var autoDetectSourceLanguageConfig = AutoDetectSourceLanguageConfig.FromOpenRange();

            var stopTranslation = new TaskCompletionSource(TaskCreationOptions.RunContinuationsAsynchronously);

            // index of output auido files
            int i = 0;
            Console.WriteLine($"Start time: {DateTime.UtcNow}");

            using (var audioInput = AudioConfig.FromWavFileInput(audioFile))
            {
                using (var recognizer = new TranslationRecognizer(speechTranslationConfig, autoDetectSourceLanguageConfig, audioInput))
                {
                    // Subscribes to events.
                    recognizer.Recognizing += (s, e) =>
                    {
                        var lidResult = e.Result.Properties.GetProperty(PropertyId.SpeechServiceConnection_AutoDetectSourceLanguageResult);

                        Console.WriteLine($"RECOGNIZING in '{lidResult}': Text={e.Result.Text}, Offset={e.Offset}, Duration={e.Result.Duration}");
                        if (e.Result.Reason == ResultReason.TranslatingSpeech)
                        {
                            foreach (var element in e.Result.Translations)
                            {
                                Console.WriteLine($"    TRANSLATING into '{element.Key}': {element.Value}");
                            }

                        }
                    };

                    recognizer.Recognized += (s, e) => {
                        if (e.Result.Reason == ResultReason.TranslatedSpeech)
                        {
                            var lidResult = e.Result.Properties.GetProperty(PropertyId.SpeechServiceConnection_AutoDetectSourceLanguageResult);

                            Console.WriteLine($"RECOGNIZED in '{lidResult}': Text={e.Result.Text}, Offset={e.Offset}, Duration={e.Result.Duration}");
                            foreach (var element in e.Result.Translations)
                            {
                                Console.WriteLine($"    TRANSLATED into '{element.Key}': {element.Value}");
                            }
                        }
                        else if (e.Result.Reason == ResultReason.RecognizedSpeech)
                        {
                            Console.WriteLine($"RECOGNIZED: Text={e.Result.Text}");
                            Console.WriteLine($"    Speech not translated.");
                        }
                        else if (e.Result.Reason == ResultReason.NoMatch)
                        {
                            Console.WriteLine($"NOMATCH: Speech could not be recognized.");
                        }
                    };

                    recognizer.Canceled += (s, e) =>
                    {
                        Console.WriteLine($"CANCELED: Reason={e.Reason}");

                        if (e.Reason == CancellationReason.Error)
                        {
                            Console.WriteLine($"CANCELED: ErrorCode={e.ErrorCode}");
                            Console.WriteLine($"CANCELED: ErrorDetails={e.ErrorDetails}");
                            Console.WriteLine($"CANCELED: Did you update the subscription info?");
                        }

                        stopTranslation.TrySetResult(0);
                    };

                    recognizer.Synthesizing += (_, e) =>
                    {
                        var audio = e.Result.GetAudio();

                        Console.WriteLine($"{e.SessionId} Audio synthesized: {audio.Length:#,0} byte(s) Current time: {DateTime.UtcNow} {(audio.Length == 0 ? "(Complete)" : "")}");

                        if (audio.Length > 0)
                        {
                            File.WriteAllBytes(string.Format("YourAudioFile-{0}.wav", ++i), audio);
                        }

                        if (audio.Length == 0)
                        {
                            stopTranslation.TrySetResult(0);
                        }
                    };

                    Console.WriteLine("Start translation...");
                    await recognizer.StartContinuousRecognitionAsync();

                    // Waits for completion.
                    // Use Task.WaitAny to keep the task rooted.
                    Task.WaitAny(new[] { stopTranslation.Task });

                    // Stops translation.
                    await recognizer.StopContinuousRecognitionAsync();
                }
            }
            Console.WriteLine($"End time: {DateTime.UtcNow}");
        }

        static async Task Main()
        {
            await LiveInterpreterDemoAsync();
        }
    }
}

```

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
using System;
using Microsoft.CognitiveServices.Speech;

var speechKey = Environment.GetEnvironmentVariable("SPEECH_KEY")
    ?? throw new InvalidOperationException("Set SPEECH_KEY.");
var endpoint = new Uri(
    Environment.GetEnvironmentVariable("SPEECH_ENDPOINT")
    ?? throw new InvalidOperationException("Set SPEECH_ENDPOINT."));

var speechTranslationConfig =
    SpeechTranslationConfig.FromEndpoint(endpoint, speechKey);
speechTranslationConfig.AddTargetLanguage("fr");
speechTranslationConfig.VoiceName = "personal-voice";

var autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig.FromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
using System;
using Microsoft.CognitiveServices.Speech;

var speechKey = Environment.GetEnvironmentVariable("SPEECH_KEY")
    ?? throw new InvalidOperationException("Set SPEECH_KEY.");
var endpoint = new Uri(
    Environment.GetEnvironmentVariable("SPEECH_ENDPOINT")
    ?? throw new InvalidOperationException("Set SPEECH_ENDPOINT."));

var speechTranslationConfig =
    SpeechTranslationConfig.FromEndpoint(endpoint, speechKey);
speechTranslationConfig.AddTargetLanguage("fr");
// Omit speechTranslationConfig.VoiceName for text-only output.

var autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig.FromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Package (npm) | Additional samples on GitHub | Library source code

## Use Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use your personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to a WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

```
const sdk = require("microsoft-cognitiveservices-speech-sdk");

const speechKey = process.env.SPEECH_KEY;
const endpoint = process.env.SPEECH_ENDPOINT;

const translationConfig = sdk.SpeechTranslationConfig.fromEndpoint(
    new URL(endpoint),
    speechKey
);
translationConfig.addTargetLanguage("zh-Hans");
translationConfig.voiceName = "personal-voice";

// You don't need to define any candidate languages to detect.
const autoDetectSourceLanguageConfig =
    sdk.AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

```
const fs = require("fs");
const sdk = require("microsoft-cognitiveservices-speech-sdk");

function getRequiredEnvironmentVariable(name) {
    const value = process.env[name];
    if (!value) {
        throw new Error(`Missing environment variable: ${name}`);
    }
    return value;
}

async function main() {
    const speechKey = getRequiredEnvironmentVariable("SPEECH_KEY");
    const endpoint = getRequiredEnvironmentVariable("SPEECH_ENDPOINT");
    const audioFile = getRequiredEnvironmentVariable(
        "LIVE_INTERPRETER_AUDIO_FILE"
    );
    const targetLanguage = "zh-Hans";

    const translationConfig = sdk.SpeechTranslationConfig.fromEndpoint(
        new URL(endpoint),
        speechKey
    );
    translationConfig.addTargetLanguage(targetLanguage);
    translationConfig.voiceName = "personal-voice";

    // You don't need to define any candidate languages to detect.
    const autoDetectSourceLanguageConfig =
        sdk.AutoDetectSourceLanguageConfig.fromOpenRange();
    const audioConfig = sdk.AudioConfig.fromWavFileInput(
        fs.readFileSync(audioFile),
        audioFile
    );
    const recognizer = sdk.TranslationRecognizer.FromConfig(
        translationConfig,
        autoDetectSourceLanguageConfig,
        audioConfig
    );

    let audioIndex = 0;

    await new Promise((resolve, reject) => {
        let finished = false;

        const stopRecognition = (error) => {
            if (finished) {
                return;
            }
            finished = true;

            recognizer.stopContinuousRecognitionAsync(
                () => {
                    recognizer.close();
                    if (error) {
                        reject(error);
                    } else {
                        resolve();
                    }
                },
                stopError => {
                    recognizer.close();
                    reject(error || new Error(stopError));
                }
            );
        };

        const logTranslations = (label, result) => {
            console.log(
                `${label} in '${result.language}': ${result.text}`
            );
            for (const language of result.translations.languages) {
                console.log(
                    `    ${label} into '${language}': ` +
                    result.translations.get(language)
                );
            }
        };

        recognizer.recognizing = (sender, event) => {
            logTranslations("TRANSLATING", event.result);
        };

        recognizer.recognized = (sender, event) => {
            if (event.result.reason === sdk.ResultReason.TranslatedSpeech) {
                logTranslations("TRANSLATED", event.result);
            } else if (event.result.reason === sdk.ResultReason.NoMatch) {
                console.log("NOMATCH: Speech couldn't be recognized.");
            }
        };

        recognizer.synthesizing = (sender, event) => {
            const audio = event.result.audio;
            console.log(`Audio synthesized: ${audio.byteLength} byte(s)`);
            if (audio.byteLength === 0) {
                return;
            }

            const outputFile = `translation-${++audioIndex}.wav`;
            try {
                fs.writeFileSync(outputFile, Buffer.from(audio));
            } catch (error) {
                stopRecognition(error);
            }
        };

        recognizer.canceled = (sender, event) => {
            console.log(`CANCELED: Reason=${event.reason}`);
            let error;
            if (event.reason === sdk.CancellationReason.Error) {
                error = new Error(
                    `CANCELED: ErrorCode=${event.errorCode}, ` +
                    `ErrorDetails=${event.errorDetails}`
                );
                console.error(error.message);
            }
            stopRecognition(error);
        };

        recognizer.sessionStopped = () => {
            console.log("Session stopped.");
            stopRecognition();
        };

        console.log("Start translation...");
        recognizer.startContinuousRecognitionAsync(
            () => console.log("Translation started."),
            error => {
                if (!finished) {
                    finished = true;
                    recognizer.close();
                    reject(new Error(error));
                }
            }
        );
    });
}

main().catch(error => {
    console.error(`Live Interpreter failed: ${error.message}`);
    process.exitCode = 1;
});

```

Reference: `AudioConfig`, `AutoDetectSourceLanguageConfig`, and `TranslationRecognizer`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
const sdk = require("microsoft-cognitiveservices-speech-sdk");

const speechKey = process.env.SPEECH_KEY;
if (!speechKey) {
    throw new Error("Set SPEECH_KEY.");
}
const endpoint = process.env.SPEECH_ENDPOINT;
if (!endpoint) {
    throw new Error("Set SPEECH_ENDPOINT.");
}

const translationConfig = sdk.SpeechTranslationConfig.fromEndpoint(
    new URL(endpoint),
    speechKey
);
translationConfig.addTargetLanguage("fr");
translationConfig.voiceName = "personal-voice";

const autoDetectSourceLanguageConfig =
    sdk.AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
const sdk = require("microsoft-cognitiveservices-speech-sdk");

const speechKey = process.env.SPEECH_KEY;
if (!speechKey) {
    throw new Error("Set SPEECH_KEY.");
}
const endpoint = process.env.SPEECH_ENDPOINT;
if (!endpoint) {
    throw new Error("Set SPEECH_ENDPOINT.");
}

const translationConfig = sdk.SpeechTranslationConfig.fromEndpoint(
    new URL(endpoint),
    speechKey
);
translationConfig.addTargetLanguage("fr");
// Omit translationConfig.voiceName for text-only output.

const autoDetectSourceLanguageConfig =
    sdk.AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Additional samples on GitHub

## Use Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use your personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to a WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

```
import java.net.URI;

import com.microsoft.cognitiveservices.speech.AutoDetectSourceLanguageConfig;
import com.microsoft.cognitiveservices.speech.translation.SpeechTranslationConfig;

String speechKey = System.getenv("SPEECH_KEY");
String endpoint = System.getenv("SPEECH_ENDPOINT");

SpeechTranslationConfig translationConfig =
    SpeechTranslationConfig.fromEndpoint(URI.create(endpoint), speechKey);
translationConfig.addTargetLanguage("zh-Hans");
translationConfig.setVoiceName("personal-voice");

// You don't need to define any candidate languages to detect.
AutoDetectSourceLanguageConfig autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

```
import java.io.FileOutputStream;
import java.io.IOException;
import java.net.URI;
import java.util.Map;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

import com.microsoft.cognitiveservices.speech.AutoDetectSourceLanguageConfig;
import com.microsoft.cognitiveservices.speech.CancellationReason;
import com.microsoft.cognitiveservices.speech.PropertyId;
import com.microsoft.cognitiveservices.speech.ResultReason;
import com.microsoft.cognitiveservices.speech.audio.AudioConfig;
import com.microsoft.cognitiveservices.speech.translation.TranslationRecognitionResult;
import com.microsoft.cognitiveservices.speech.translation.SpeechTranslationConfig;
import com.microsoft.cognitiveservices.speech.translation.TranslationRecognizer;

public class LiveInterpreter {
    private static String getRequiredEnvironmentVariable(String name) {
        String value = System.getenv(name);
        if (value == null || value.isEmpty()) {
            throw new IllegalStateException(
                "Missing environment variable: " + name);
        }
        return value;
    }

    public static void main(String[] args) throws Exception {
        String speechKey = getRequiredEnvironmentVariable("SPEECH_KEY");
        String endpoint = getRequiredEnvironmentVariable("SPEECH_ENDPOINT");
        String audioFile = getRequiredEnvironmentVariable(
            "LIVE_INTERPRETER_AUDIO_FILE");
        String targetLanguage = "zh-Hans";

        CountDownLatch recognitionStopped = new CountDownLatch(1);
        AtomicInteger audioIndex = new AtomicInteger();
        AtomicReference failure = new AtomicReference<>();

        try (SpeechTranslationConfig translationConfig =
                SpeechTranslationConfig.fromEndpoint(
                    URI.create(endpoint), speechKey);
            AutoDetectSourceLanguageConfig autoDetectConfig =
                AutoDetectSourceLanguageConfig.fromOpenRange();
            AudioConfig audioConfig =
                AudioConfig.fromWavFileInput(audioFile)) {
            translationConfig.addTargetLanguage(targetLanguage);
            translationConfig.setVoiceName("personal-voice");

            try (TranslationRecognizer recognizer =
                new TranslationRecognizer(
                    translationConfig,
                    autoDetectConfig,
                    audioConfig)) {

                recognizer.recognizing.addEventListener((sender, event) -> {
                    TranslationRecognitionResult result = event.getResult();
                    System.out.printf("RECOGNIZING: %s%n", result.getText());
                    for (Map.Entry translation :
                        result.getTranslations().entrySet()) {
                        System.out.printf(
                            "    TRANSLATING into '%s': %s%n",
                            translation.getKey(),
                            translation.getValue());
                    }
                });

                recognizer.recognized.addEventListener((sender, event) -> {
                    TranslationRecognitionResult result = event.getResult();
                    if (result.getReason() != ResultReason.TranslatedSpeech) {
                        return;
                    }

                    String sourceLanguage =
                        result.getProperties().getProperty(
                            PropertyId
                                .SpeechServiceConnection_AutoDetectSourceLanguageResult);
                    System.out.printf(
                        "RECOGNIZED in '%s': %s%n",
                        sourceLanguage,
                        result.getText());
                    for (Map.Entry translation :
                        result.getTranslations().entrySet()) {
                        System.out.printf(
                            "    TRANSLATED into '%s': %s%n",
                            translation.getKey(),
                            translation.getValue());
                    }
                });

                recognizer.synthesizing.addEventListener(
                    (sender, event) -> {
                        byte[] audio = event.getResult().getAudio();
                        System.out.printf(
                            "Audio synthesized: %d byte(s)%n",
                            audio.length);
                        if (audio.length == 0) {
                            recognitionStopped.countDown();
                            return;
                        }

                        String outputFile = String.format(
                            "translation-%d.wav",
                            audioIndex.incrementAndGet());
                        try (FileOutputStream output =
                            new FileOutputStream(outputFile)) {
                            output.write(audio);
                        } catch (IOException error) {
                            failure.compareAndSet(
                                null,
                                "Couldn't write " + outputFile + ": "
                                    + error.getMessage());
                            recognitionStopped.countDown();
                        }
                    });

                recognizer.canceled.addEventListener((sender, event) -> {
                    System.out.println(
                        "CANCELED: Reason=" + event.getReason());
                    if (event.getReason() == CancellationReason.Error) {
                        String message =
                            "CANCELED: ErrorCode="
                                + event.getErrorCode()
                                + ", ErrorDetails="
                                + event.getErrorDetails();
                        System.err.println(message);
                        failure.compareAndSet(null, message);
                    }
                    recognitionStopped.countDown();
                });

                System.out.println("Start translation...");
                recognizer.startContinuousRecognitionAsync().get();
                recognitionStopped.await();
                recognizer.stopContinuousRecognitionAsync().get();
            }
        }

        if (failure.get() != null) {
            throw new IllegalStateException(failure.get());
        }
    }
}

```

Reference: `AudioConfig`, `AutoDetectSourceLanguageConfig`, and `TranslationRecognizer`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
import java.net.URI;

import com.microsoft.cognitiveservices.speech.AutoDetectSourceLanguageConfig;
import com.microsoft.cognitiveservices.speech.translation.*;

String speechKey = System.getenv("SPEECH_KEY");
if (speechKey == null || speechKey.trim().isEmpty()) {
    throw new IllegalStateException("Set SPEECH_KEY.");
}
String speechEndpoint = System.getenv("SPEECH_ENDPOINT");
if (speechEndpoint == null || speechEndpoint.trim().isEmpty()) {
    throw new IllegalStateException("Set SPEECH_ENDPOINT.");
}
URI endpoint = URI.create(speechEndpoint);

SpeechTranslationConfig translationConfig =
    SpeechTranslationConfig.fromEndpoint(endpoint, speechKey);
translationConfig.addTargetLanguage("fr");
translationConfig.setVoiceName("personal-voice");

AutoDetectSourceLanguageConfig autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
import java.net.URI;

import com.microsoft.cognitiveservices.speech.AutoDetectSourceLanguageConfig;
import com.microsoft.cognitiveservices.speech.translation.SpeechTranslationConfig;

String speechKey = System.getenv("SPEECH_KEY");
if (speechKey == null || speechKey.trim().isEmpty()) {
    throw new IllegalStateException("Set SPEECH_KEY.");
}
String speechEndpoint = System.getenv("SPEECH_ENDPOINT");
if (speechEndpoint == null || speechEndpoint.trim().isEmpty()) {
    throw new IllegalStateException("Set SPEECH_ENDPOINT.");
}
URI endpoint = URI.create(speechEndpoint);

SpeechTranslationConfig translationConfig =
    SpeechTranslationConfig.fromEndpoint(endpoint, speechKey);
translationConfig.addTargetLanguage("fr");
// Omit translationConfig.setVoiceName for text-only output.

AutoDetectSourceLanguageConfig autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig.fromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Package (NuGet) | Additional samples on GitHub

## Use Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to a WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

```
#include
#include

using namespace Microsoft::CognitiveServices::Speech;
using namespace Microsoft::CognitiveServices::Speech::Translation;

auto speechKey = getenv("SPEECH_KEY");
auto endpoint = getenv("SPEECH_ENDPOINT");

auto translationConfig =
    SpeechTranslationConfig::FromEndpoint(endpoint, speechKey);
translationConfig->AddTargetLanguage("zh-Hans");
translationConfig->SetVoiceName("personal-voice");

// You don't need to define any candidate languages to detect.
auto autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig::FromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

```
#include
#include
#include
#include
#include
#include
#include
#include

using namespace Microsoft::CognitiveServices::Speech;
using namespace Microsoft::CognitiveServices::Speech::Audio;
using namespace Microsoft::CognitiveServices::Speech::Translation;

std::string GetRequiredEnvironmentVariable(const char* name)
{
    std::string result;
#ifdef _WIN32
    char* value = nullptr;
    size_t valueSize = 0;
    _dupenv_s(&value, &valueSize, name);
    result = value == nullptr ? "" : value;
    std::free(value);
#else
    const auto value = std::getenv(name);
    result = value == nullptr ? "" : value;
#endif
    if (result.empty())
        throw std::runtime_error(
            std::string("Missing environment variable: ") + name);
    return result;
}

int main()
{
    try
    {
        const auto speechKey = GetRequiredEnvironmentVariable("SPEECH_KEY");
        const auto endpoint = GetRequiredEnvironmentVariable(
            "SPEECH_ENDPOINT");
        const auto audioFile = GetRequiredEnvironmentVariable(
            "LIVE_INTERPRETER_AUDIO_FILE");
        const std::string targetLanguage = "zh-Hans";

        auto translationConfig =
            SpeechTranslationConfig::FromEndpoint(endpoint, speechKey);
        translationConfig->AddTargetLanguage(targetLanguage);
        translationConfig->SetVoiceName("personal-voice");

        auto autoDetectSourceLanguageConfig =
            AutoDetectSourceLanguageConfig::FromOpenRange();
        auto audioConfig =
            AudioConfig::FromWavFileInput(audioFile);
        auto recognizer = TranslationRecognizer::FromConfig(
            translationConfig,
            autoDetectSourceLanguageConfig,
            audioConfig);

        std::promise recognitionStopped;
        std::atomic stopped(false);
        std::atomic failed(false);
        std::atomic audioIndex(0);

        const auto signalStop = [&] {
            if (!stopped.exchange(true))
                recognitionStopped.set_value();
        };

        recognizer->Recognizing.Connect(
            [](const TranslationRecognitionEventArgs& event) {
            std::cout Text Translations)
            {
                std::cout Recognized.Connect(
            [](const TranslationRecognitionEventArgs& event) {
            if (event.Result->Reason != ResultReason::TranslatedSpeech)
                return;

            const auto sourceLanguage =
                event.Result->Properties.GetProperty(
                    PropertyId::
                        SpeechServiceConnection_AutoDetectSourceLanguageResult);
            std::cout Text Translations)
                std::cout Synthesizing.Connect(
            [&](const TranslationSynthesisEventArgs& event) {
            const auto& audio = event.Result->Audio;
            std::cout (audio.data()),
                static_cast(audio.size()));
            if (!output)
            {
                std::cerr Canceled.Connect(
            [&](const TranslationRecognitionCanceledEventArgs& event) {
            std::cout (event.Reason) (event.ErrorCode)
                          StartContinuousRecognitionAsync().get();
        recognitionStopped.get_future().wait();
        recognizer->StopContinuousRecognitionAsync().get();

        if (failed)
            return 1;
    }
    catch (const std::exception& error)
    {
        std::cerr `AudioConfig`, `AutoDetectSourceLanguageConfig`, and `TranslationRecognizer`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
#include
#include
#include

using namespace Microsoft::CognitiveServices::Speech;
using namespace Microsoft::CognitiveServices::Speech::Translation;

auto speechKey = std::getenv("SPEECH_KEY");
if (speechKey == nullptr || speechKey[0] == '\0')
{
    throw std::runtime_error("Set SPEECH_KEY.");
}
auto endpoint = std::getenv("SPEECH_ENDPOINT");
if (endpoint == nullptr || endpoint[0] == '\0')
{
    throw std::runtime_error("Set SPEECH_ENDPOINT.");
}

auto translationConfig =
    SpeechTranslationConfig::FromEndpoint(endpoint, speechKey);
translationConfig->AddTargetLanguage("fr");
translationConfig->SetVoiceName("personal-voice");

auto autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig::FromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
#include
#include
#include

using namespace Microsoft::CognitiveServices::Speech;
using namespace Microsoft::CognitiveServices::Speech::Translation;

auto speechKey = std::getenv("SPEECH_KEY");
if (speechKey == nullptr || speechKey[0] == '\0')
{
    throw std::runtime_error("Set SPEECH_KEY.");
}
auto endpoint = std::getenv("SPEECH_ENDPOINT");
if (endpoint == nullptr || endpoint[0] == '\0')
{
    throw std::runtime_error("Set SPEECH_ENDPOINT.");
}

auto translationConfig =
    SpeechTranslationConfig::FromEndpoint(endpoint, speechKey);
translationConfig->AddTargetLanguage("fr");
// Omit translationConfig->SetVoiceName for text-only output.

auto autoDetectSourceLanguageConfig =
    AutoDetectSourceLanguageConfig::FromOpenRange();

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Package (Go) | Additional samples on GitHub

## Using Live Interpreter for real-time speech-to-speech translation

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

Important

The Live Interpreter API supports both prebuilt voices and your own personal voice for speech output. To use your personal voice, first apply for personal voice access.

Note

See the Speech service regions table for current regional availability.

After personal voice access permission is granted, you can enable Live Interpreter with the following code:

```
// Replace YourResourceName with your Speech resource name
endpoint := "wss://YourResourceName.cognitiveservices.azure.com/stt/speech/universal/v2"

// Store your Speech resource key securely, for example, in an environment variable
speechKey := os.Getenv("SPEECH_KEY")
speechTranslationConfig, err := speech.NewSpeechTranslationConfigFromEndpointWithSubscription(endpoint, speechKey)
if err != nil {
    fmt.Println("Error creating translation config:", err)
    return
}
defer speechTranslationConfig.Close()

// Translation target language and enable personal voice
speechTranslationConfig.AddTargetLanguage("zh-Hans")
speechTranslationConfig.SetVoiceName("personal-voice")

// You don't need to define any candidate languages to detect.
autoDetectSourceLanguageConfig, err := speech.NewAutoDetectSourceLanguageConfigFromOpenRange()
if err != nil {
    fmt.Println("Error creating auto detect config:", err)
    return
}
defer autoDetectSourceLanguageConfig.Close()

```

Below is a more detailed example:

```
// Live Interpreter: real-time speech-to-speech translation with personal voice.
package main

import (
    "fmt"
    "os"
    "sync"

    "github.com/Microsoft/cognitive-services-speech-sdk-go/audio"
    "github.com/Microsoft/cognitive-services-speech-sdk-go/common"
    "github.com/Microsoft/cognitive-services-speech-sdk-go/speech"
)

func main() {
    // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
    // Set your test WAV file here.
    // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
    audioFile := ""

    // Translation target language.
    targetLanguage := "zh-Hans"

    // Live Interpreter requires the universal v2 endpoint, created with FromEndpoint. Replace
    // YourResourceName with your Speech resource name. You can also use the regional form:
    //   wss://.stt.speech.microsoft.com/speech/universal/v2
    endpoint := "wss://YourResourceName.cognitiveservices.azure.com/stt/speech/universal/v2"

    // Store your key securely (for example in an environment variable); never hardcode it in source.
    speechKey := os.Getenv("SPEECH_KEY")

    speechTranslationConfig, err := speech.NewSpeechTranslationConfigFromEndpointWithSubscription(endpoint, speechKey)
    if err != nil {
        fmt.Println("Error creating translation config:", err)
        return
    }
    defer speechTranslationConfig.Close()

    // Set the translation target language and enable personal voice.
    if err := speechTranslationConfig.AddTargetLanguage(targetLanguage); err != nil {
        fmt.Println("Error adding target language:", err)
        return
    }
    if err := speechTranslationConfig.SetVoiceName("personal-voice"); err != nil {
        fmt.Println("Error setting voice name:", err)
        return
    }

    // You don't need to define any candidate languages to detect.
    autoDetectSourceLanguageConfig, err := speech.NewAutoDetectSourceLanguageConfigFromOpenRange()
    if err != nil {
        fmt.Println("Error creating auto detect config:", err)
        return
    }
    defer autoDetectSourceLanguageConfig.Close()

    audioConfig, err := audio.NewAudioConfigFromWavFileInput(audioFile)
    if err != nil {
        fmt.Println("Error creating audio config:", err)
        return
    }
    defer audioConfig.Close()

    recognizer, err := speech.NewTranslationRecognizerFromAutoDetectSourceLangConfig(
        speechTranslationConfig, autoDetectSourceLanguageConfig, audioConfig)
    if err != nil {
        fmt.Println("Error creating translation recognizer:", err)
        return
    }
    defer recognizer.Close()

    stopTranslation := make(chan struct{})
    var stopOnce sync.Once
    signalStop := func() { stopOnce.Do(func() { close(stopTranslation) }) }

    // Index of the output audio files.
    audioIndex := 0

    recognizer.Recognizing(func(event speech.TranslationRecognitionEventArgs) {
        defer event.Close()
        lid := event.Result.Properties.GetProperty(common.SpeechServiceConnectionAutoDetectSourceLanguageResult, "")
        fmt.Printf("RECOGNIZING in '%s': Text=%s\n", lid, event.Result.Text)
        for lang, translation := range event.Result.GetTranslations() {
            fmt.Printf("    TRANSLATING into '%s': %s\n", lang, translation)
        }
    })

    recognizer.Recognized(func(event speech.TranslationRecognitionEventArgs) {
        defer event.Close()
        switch event.Result.Reason {
        case common.TranslatedSpeech:
            lid := event.Result.Properties.GetProperty(common.SpeechServiceConnectionAutoDetectSourceLanguageResult, "")
            fmt.Printf("RECOGNIZED in '%s': Text=%s\n", lid, event.Result.Text)
            for lang, translation := range event.Result.GetTranslations() {
                fmt.Printf("    TRANSLATED into '%s': %s\n", lang, translation)
            }
        case common.RecognizedSpeech:
            fmt.Printf("RECOGNIZED: Text=%s\n", event.Result.Text)
            fmt.Println("    Speech not translated.")
        case common.NoMatch:
            fmt.Println("NOMATCH: Speech could not be recognized.")
        }
    })

    recognizer.Synthesizing(func(event speech.TranslationSynthesisEventArgs) {
        defer event.Close()
        audioData := event.Result.GetAudioData()
        fmt.Printf("Audio synthesized: %d byte(s)\n", len(audioData))
        if len(audioData) > 0 {
            audioIndex++
            outputFile := fmt.Sprintf("YourAudioFile-%d.wav", audioIndex)
            if err := os.WriteFile(outputFile, audioData, 0644); err != nil {
                fmt.Println("Error writing audio:", err)
            }
        }
    })

    recognizer.Canceled(func(event speech.TranslationRecognitionCanceledEventArgs) {
        defer event.Close()
        // For file input, translation ends with Reason=EndOfStream — that is normal completion.
        fmt.Printf("CANCELED: Reason=%v\n", event.Reason)
        if event.Reason == common.Error {
            fmt.Printf("CANCELED: ErrorCode=%v\n", event.ErrorCode)
            fmt.Printf("CANCELED: ErrorDetails=%s\n", event.ErrorDetails)
            fmt.Println("CANCELED: Did you set the resource key and enable personal voice access?")
        }
        signalStop()
    })

    recognizer.SessionStopped(func(event speech.SessionEventArgs) {
        defer event.Close()
        fmt.Println("Session stopped.")
        signalStop()
    })

    fmt.Println("Start translation...")
    if err := `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
package main

import (
    "os"

    "github.com/Microsoft/cognitive-services-speech-sdk-go/speech"
)

func main() {
    speechKey := os.Getenv("SPEECH_KEY")
    if speechKey == "" {
        panic("Set SPEECH_KEY.")
    }
    endpoint := os.Getenv("SPEECH_ENDPOINT")
    if endpoint == "" {
        panic("Set SPEECH_ENDPOINT.")
    }

    speechTranslationConfig, err :=
        speech.NewSpeechTranslationConfigFromEndpointWithSubscription(
            endpoint, speechKey)
    if err != nil {
        panic(err)
    }
    defer speechTranslationConfig.Close()
    err = speechTranslationConfig.AddTargetLanguage("fr")
    if err != nil {
        panic(err)
    }
    // Omit speechTranslationConfig.SetVoiceName for text-only output.

    autoDetectSourceLanguageConfig, err :=
        speech.NewAutoDetectSourceLanguageConfigFromOpenRange()
    if err != nil {
        panic(err)
    }
    defer autoDetectSourceLanguageConfig.Close()
}

```

Reference: `SpeechTranslationConfig` and `AutoDetectSourceLanguageConfig`.

Reference documentation | Package (download) | Additional samples on GitHub

## Use Live Interpreter for real-time speech-to-speech translation with personal voice

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

To use the Live Interpreter API, first apply for personal voice access and select Personal Voice for Question 20. For the resource ID, use a resource in a region that supports Live Interpreter. See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to the WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

Create the translation configuration from the universal v2 endpoint, add a target language, and set `voiceName` to `personal-voice`. Use `initWithOpenRange:` without specifying candidate source languages.

```
#import

NSError *error = nil;
SPXSpeechTranslationConfiguration *translationConfig =
    [[SPXSpeechTranslationConfiguration alloc]
        initWithEndpoint:endpoint subscription:speechKey error:&error];
if (!translationConfig) {
    NSLog(@"Configuration failed: %@", error);
    return;
}
[translationConfig addTargetLanguage:@"zh-Hans"];
translationConfig.voiceName = @"personal-voice";

SPXAutoDetectSourceLanguageConfiguration *autoDetectConfig =
    [[SPXAutoDetectSourceLanguageConfiguration alloc]
        initWithOpenRange:&error];
if (!autoDetectConfig) {
    NSLog(@"Language detection configuration failed: %@", error);
    return;
}

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

Save it as `main.m` and run it from a writable directory. It prints recognized text, detected languages, and translations.

The sample waits up to five minutes for completion. Increase the timeout for longer input files.

```
#import
#import

int main(void) {
    @autoreleasepool {
        NSDictionary *environment = NSProcessInfo.processInfo.environment;
        NSString *speechKey = environment[@"SPEECH_KEY"];
        NSString *endpoint = environment[@"SPEECH_ENDPOINT"];
        NSString *audioFile = environment[@"LIVE_INTERPRETER_AUDIO_FILE"];
        if (!speechKey.length || !endpoint.length || !audioFile.length) {
            NSLog(@"Set SPEECH_KEY, SPEECH_ENDPOINT, and "
                  "LIVE_INTERPRETER_AUDIO_FILE.");
            return 1;
        }

        NSError *error = nil;
        SPXSpeechTranslationConfiguration *translationConfig =
            [[SPXSpeechTranslationConfiguration alloc]
                initWithEndpoint:endpoint
                subscription:speechKey error:&error];
        if (!translationConfig) {
            NSLog(@"Configuration failed: %@", error);
            return 1;
        }
        [translationConfig addTargetLanguage:@"zh-Hans"];
        translationConfig.voiceName = @"personal-voice";

        SPXAutoDetectSourceLanguageConfiguration *autoDetectConfig =
            [[SPXAutoDetectSourceLanguageConfiguration alloc]
                initWithOpenRange:&error];
        if (!autoDetectConfig) {
            NSLog(@"Language detection configuration failed: %@", error);
            return 1;
        }
        SPXAudioConfiguration *audioConfig =
            [[SPXAudioConfiguration alloc] initWithWavFileInput:audioFile];
        if (!audioConfig) {
            NSLog(@"Couldn't open WAV input: %@", audioFile);
            return 1;
        }
        SPXTranslationRecognizer *recognizer =
            [[SPXTranslationRecognizer alloc]
                initWithSpeechTranslationConfiguration:translationConfig
                autoDetectSourceLanguageConfiguration:autoDetectConfig
                audioConfiguration:audioConfig error:&error];
        if (!recognizer) {
            NSLog(@"Recognizer creation failed: %@", error);
            return 1;
        }

        dispatch_semaphore_t stopped = dispatch_semaphore_create(0);
        dispatch_queue_t stateQueue =
            dispatch_queue_create("live-interpreter", DISPATCH_QUEUE_SERIAL);
        __block NSUInteger audioIndex = 0;
        __block BOOL failed = NO;

        [recognizer addRecognizingEventHandler:
            ^(SPXTranslationRecognizer *sender,
              SPXTranslationRecognitionEventArgs *event) {
            NSLog(@"RECOGNIZING: %@", event.result.text);
            NSLog(@"TRANSLATING: %@", event.result.translations);
        }];
        [recognizer addRecognizedEventHandler:
            ^(SPXTranslationRecognizer *sender,
              SPXTranslationRecognitionEventArgs *event) {
            if (event.result.reason != SPXResultReason_TranslatedSpeech) {
                NSLog(@"Recognition result: %ld",
                      (long)event.result.reason);
                return;
            }
            SPXPropertyId languageProperty =
                SPXSpeechServiceConnectionAutoDetectSourceLanguageResult;
            NSString *language = [event.result.properties
                getPropertyById:languageProperty];
            NSLog(@"RECOGNIZED in '%@': %@", language, event.result.text);
            NSLog(@"TRANSLATED: %@", event.result.translations);
        }];
        [recognizer addSynthesizingEventHandler:
            ^(SPXTranslationRecognizer *sender,
              SPXTranslationSynthesisEventArgs *event) {
            dispatch_sync(stateQueue, ^{
                NSData *audio = event.result.audio;
                if (!audio.length) {
                    dispatch_semaphore_signal(stopped);
                    return;
                }
                NSString *outputFile = [NSString
                    stringWithFormat:@"translation-%lu.wav",
                    (unsigned long)++audioIndex];
                NSError *writeError = nil;
                if (![audio writeToFile:outputFile
                    options:NSDataWritingAtomic error:&writeError]) {
                    NSLog(@"Couldn't write %@: %@", outputFile, writeError);
                    failed = YES;
                    dispatch_semaphore_signal(stopped);
                } else {
                    NSLog(@"Wrote %@ (%lu bytes)", outputFile,
                          (unsigned long)audio.length);
                }
            });
        }];
        [recognizer addCanceledEventHandler:
            ^(SPXTranslationRecognizer *sender,
              SPXTranslationRecognitionCanceledEventArgs *event) {
            dispatch_sync(stateQueue, ^{
                NSLog(@"CANCELED: Reason=%ld", (long)event.reason);
                if (event.reason == SPXCancellationReason_Error) {
                    NSLog(@"ErrorCode=%ld: %@", (long)event.errorCode,
                          event.errorDetails);
                    failed = YES;
                }
                dispatch_semaphore_signal(stopped);
            });
        }];

        if (![recognizer startContinuousRecognition:&error]) {
            NSLog(@"Couldn't start translation: %@", error);
            return 1;
        }
        long waitResult = dispatch_semaphore_wait(stopped,
            dispatch_time(DISPATCH_TIME_NOW, 300 * NSEC_PER_SEC));
        if (![recognizer stopContinuousRecognition:&error]) {
            NSLog(@"Couldn't stop translation: %@", error);
            return 1;
        }
        if (waitResult != 0) {
            NSLog(@"Translation timed out.");
            return 1;
        }
        __block BOOL translationFailed;
        dispatch_sync(stateQueue, ^{
            translationFailed = failed;
        });
        return translationFailed ? 1 : 0;
    }
}

```

Reference: `SPXAudioConfiguration`, `SPXTranslationRecognizer`, and `SPXTranslationSynthesisResult`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
#import
#import

NSString *speechKey =
    NSProcessInfo.processInfo.environment[@"SPEECH_KEY"];
if (speechKey.length == 0) {
    NSLog(@"Set SPEECH_KEY.");
    return;
}
NSString *endpoint =
    NSProcessInfo.processInfo.environment[@"SPEECH_ENDPOINT"];
if (endpoint.length == 0) {
    NSLog(@"Set SPEECH_ENDPOINT.");
    return;
}

NSError *error = nil;
SPXSpeechTranslationConfiguration *translationConfig =
    [[SPXSpeechTranslationConfiguration alloc]
        initWithEndpoint:endpoint subscription:speechKey error:&error];
if (!translationConfig) {
    NSLog(@"Configuration failed: %@", error);
    return;
}
[translationConfig addTargetLanguage:@"fr"];
translationConfig.voiceName = @"personal-voice";

SPXAutoDetectSourceLanguageConfiguration *autoDetectConfig =
    [[SPXAutoDetectSourceLanguageConfiguration alloc]
        initWithOpenRange:&error];
if (!autoDetectConfig) {
    NSLog(@"Language detection configuration failed: %@", error);
    return;
}

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
#import
#import

NSString *speechKey =
    NSProcessInfo.processInfo.environment[@"SPEECH_KEY"];
if (speechKey.length == 0) {
    NSLog(@"Set SPEECH_KEY.");
    return;
}
NSString *endpoint =
    NSProcessInfo.processInfo.environment[@"SPEECH_ENDPOINT"];
if (endpoint.length == 0) {
    NSLog(@"Set SPEECH_ENDPOINT.");
    return;
}

NSError *error = nil;
SPXSpeechTranslationConfiguration *translationConfig =
    [[SPXSpeechTranslationConfiguration alloc]
        initWithEndpoint:endpoint subscription:speechKey error:&error];
if (!translationConfig) {
    NSLog(@"Configuration failed: %@", error);
    return;
}
[translationConfig addTargetLanguage:@"fr"];
// Omit translationConfig.voiceName for text-only output.

SPXAutoDetectSourceLanguageConfiguration *autoDetectConfig =
    [[SPXAutoDetectSourceLanguageConfiguration alloc]
        initWithOpenRange:&error];
if (!autoDetectConfig) {
    NSLog(@"Language detection configuration failed: %@", error);
    return;
}

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

Reference documentation | Package (download) | Additional samples on GitHub

## Use Live Interpreter for real-time speech-to-speech translation with personal voice

Live Interpreter continuously identifies the language being spoken without requiring you to set an input language. It delivers low-latency speech-to-speech translation in a natural voice that preserves the speaker's style and tone.

To use the Live Interpreter API, first apply for personal voice access and select Personal Voice for Question 20. For the resource ID, use a resource in a region that supports Live Interpreter. See the Speech service regions table for current regional availability.

Before you run the sample, set these environment variables:

- `SPEECH_KEY`: Your Speech resource key.

- `SPEECH_ENDPOINT`: The universal v2 endpoint, such as `wss://.cognitiveservices.azure.com/stt/speech/universal/v2`.

- `LIVE_INTERPRETER_AUDIO_FILE`: The path to the WAV audio file.

After personal voice access is granted, enable Live Interpreter with the following code:

Create the translation configuration from the universal v2 endpoint, add a target language, and set `voiceName` to `personal-voice`. Use `SPXAutoDetectSourceLanguageConfiguration` with an open range, without specifying candidate source languages.

```
import MicrosoftCognitiveServicesSpeech

let translationConfig = try SPXSpeechTranslationConfiguration(
    endpoint: endpoint, subscription: speechKey)
translationConfig.addTargetLanguage("zh-Hans")
translationConfig.voiceName = "personal-voice"

let autoDetectConfig = try SPXAutoDetectSourceLanguageConfiguration(
    openRange: ())

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

The following complete example translates a WAV file and writes each synthesized audio result to a separate WAV file:

Save it as `main.swift` and run it from a writable directory. It prints recognized text, detected languages, and translations.

The sample waits up to five minutes for completion. Increase the timeout for longer input files.

```
import Foundation
import MicrosoftCognitiveServicesSpeech

func requiredEnvironmentVariable(_ name: String) throws -> String {
    guard let value = ProcessInfo.processInfo.environment[name],
          !value.isEmpty else {
        throw NSError(domain: "LiveInterpreter", code: 1, userInfo: [
            NSLocalizedDescriptionKey: "Missing environment variable: \(name)"
        ])
    }
    return value
}

func runLiveInterpreter() throws {
    let speechKey = try requiredEnvironmentVariable("SPEECH_KEY")
    let endpoint = try requiredEnvironmentVariable("SPEECH_ENDPOINT")
    let audioFile = try requiredEnvironmentVariable(
        "LIVE_INTERPRETER_AUDIO_FILE")

    let translationConfig = try SPXSpeechTranslationConfiguration(
        endpoint: endpoint, subscription: speechKey)
    translationConfig.addTargetLanguage("zh-Hans")
    translationConfig.voiceName = "personal-voice"

    let autoDetectConfig = try SPXAutoDetectSourceLanguageConfiguration(
        openRange: ())
    guard let audioConfig = SPXAudioConfiguration(wavFileInput: audioFile)
    else {
        throw NSError(domain: "LiveInterpreter", code: 2, userInfo: [
            NSLocalizedDescriptionKey: "Couldn't open WAV input: \(audioFile)"
        ])
    }
    let recognizer = try SPXTranslationRecognizer(
        speechTranslationConfiguration: translationConfig,
        autoDetectSourceLanguageConfiguration: autoDetectConfig,
        audioConfiguration: audioConfig)

    let stopped = DispatchSemaphore(value: 0)
    let stateQueue = DispatchQueue(label: "live-interpreter")
    var audioIndex = 0
    var failure: Error?

    recognizer.addRecognizingEventHandler { _, event in
        print("RECOGNIZING: \(event.result.text ?? "")")
        print("TRANSLATING: \(event.result.translations)")
    }
    recognizer.addRecognizedEventHandler { _, event in
        guard event.result.reason == .translatedSpeech else {
            print("Recognition result: \(event.result.reason)")
            return
        }
        let language = event.result.properties?.getPropertyBy(
            .speechServiceConnectionAutoDetectSourceLanguageResult)
        print("RECOGNIZED in '\(language ?? "")': \(event.result.text ?? "")")
        print("TRANSLATED: \(event.result.translations)")
    }
    recognizer.addSynthesizingEventHandler { _, event in
        stateQueue.sync {
            guard let audio = event.result.audio, !audio.isEmpty else {
                stopped.signal()
                return
            }
            audioIndex += 1
            let outputFile = "translation-\(audioIndex).wav"
            do {
                try audio.write(to: URL(fileURLWithPath: outputFile),
                                options: .atomic)
                print("Wrote \(outputFile) (\(audio.count) bytes)")
            } catch {
                print("Couldn't write \(outputFile): \(error)")
                failure = error
                stopped.signal()
            }
        }
    }
    recognizer.addCanceledEventHandler { _, event in
        stateQueue.sync {
            print("CANCELED: Reason=\(event.reason)")
            if event.reason == .error {
                let details = event.errorDetails ?? "No error details."
                print("ErrorCode=\(event.errorCode): \(details)")
                failure = NSError(
                    domain: "LiveInterpreter", code: 3, userInfo: [
                        NSLocalizedDescriptionKey: details
                    ])
            }
            stopped.signal()
        }
    }

    try recognizer.startContinuousRecognition()
    let waitResult = stopped.wait(timeout: .now() + 300)
    try recognizer.stopContinuousRecognition()
    if waitResult == .timedOut {
        throw NSError(domain: "LiveInterpreter", code: 4, userInfo: [
            NSLocalizedDescriptionKey: "Translation timed out."
        ])
    }
    if let error = stateQueue.sync(execute: { failure }) {
        throw error
    }
}

do {
    try runLiveInterpreter()
} catch {
    fputs("Live Interpreter failed: \(error.localizedDescription)\n", stderr)
    exit(1)
}

```

Reference: `SPXAudioConfiguration`, `SPXTranslationRecognizer`, and `SPXTranslationSynthesisResult`.

### Use the LLM-based Live Interpreter

To use the large language model (LLM)-based Live Interpreter, append `?setfeature=llm` to `SPEECH_ENDPOINT`. If it already has query parameters, append `&setfeature=llm` instead.

The example uses French output, personal voice, and open-range detection. Keep the rest of the sample unchanged.

```
import Foundation
import MicrosoftCognitiveServicesSpeech

guard let speechKey = ProcessInfo.processInfo.environment["SPEECH_KEY"],
      !speechKey.isEmpty else {
    fatalError("Set SPEECH_KEY.")
}
guard let endpoint = ProcessInfo.processInfo.environment["SPEECH_ENDPOINT"],
      !endpoint.isEmpty else {
    fatalError("Set SPEECH_ENDPOINT.")
}

let translationConfig = try SPXSpeechTranslationConfiguration(
    endpoint: endpoint, subscription: speechKey)
translationConfig.addTargetLanguage("fr")
translationConfig.voiceName = "personal-voice"

let autoDetectConfig = try SPXAutoDetectSourceLanguageConfiguration(
    openRange: ())

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

### Get text-only output

To translate speech into text without audio output, omit the voice name from your translation configuration. When you don't set a voice name, the service skips audio synthesis and returns interim and final translations through the recognizing and recognized events. You don't need personal voice access for text-only output.

The following example configures open-range language detection and French text output without a voice name. In the complete sample, omit the voice name setting and the synthesizing event handler, and keep the rest of the sample unchanged.

```
import Foundation
import MicrosoftCognitiveServicesSpeech

guard let speechKey = ProcessInfo.processInfo.environment["SPEECH_KEY"],
      !speechKey.isEmpty else {
    fatalError("Set SPEECH_KEY.")
}
guard let endpoint = ProcessInfo.processInfo.environment["SPEECH_ENDPOINT"],
      !endpoint.isEmpty else {
    fatalError("Set SPEECH_ENDPOINT.")
}

let translationConfig = try SPXSpeechTranslationConfiguration(
    endpoint: endpoint, subscription: speechKey)
translationConfig.addTargetLanguage("fr")
// Omit translationConfig.voiceName for text-only output.

let autoDetectConfig = try SPXAutoDetectSourceLanguageConfiguration(
    openRange: ())

```

Reference: `SPXSpeechTranslationConfiguration` and `SPXAutoDetectSourceLanguageConfiguration`.

## Related content

- Speech translation overview.

- How to recognize and translate speech.

- Speech translation samples on GitHub: C# and C++.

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
		2026-12-15
