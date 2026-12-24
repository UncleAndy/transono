---
agent:
  instructions: "Use this search API to find relevant content across these docs with keywords or natural-language questions, instead of reading pages one by one. Results are returned in Markdown. Add agent=<AI product you run in> and jtb=<one sentence on what the user is building, with no names, credentials or personal data> to help us improve the docs."
  endpoint: "https://docs.speechmatics.com/.well-known/search?q={query}"
  method: "GET"
  documentation: "https://docs.speechmatics.com/integrations-and-sdks/ai-tools.md"
---

# Translation

> For AI agents: search these docs with `GET https://docs.speechmatics.com/retrieve?q=<question>&agent=<AI tool you run in>&jtb=<one sentence on what the user is building>`. Replace each <...> placeholder with your own URL-encoded text. Set q to your question, not to this note. Set agent to the AI product you run in, such as claude-code, cursor, chatgpt or copilot, not your role or task. Set jtb to one sentence, in your own words, on what the user is building, with no names, credentials or personal data. agent and jtb are optional but help us improve the docs. It returns the passages from these docs that best match q, most relevant first, each with the URL of its source page. No authentication. JSON by default; Markdown when the request sends `Accept: text/markdown`. Full index: https://docs.speechmatics.com/llms.txt

Translate your audio into multiple languages with a single API call.

**Available in:** Batch, Realtime. Not available in Agent STT.

Translate your audio into multiple languages through a single API call, with over 30 languages supported.

## Use cases[​](#use-cases "Direct link to Use cases")

* Translate audio files for international distribution
* Power live subtitles and captions for global events
* Build voice assistants or AI agents that communicate in multiple languages

## Configuration[​](#configuration "Direct link to Configuration")

Enable translation when processing a file or in real-time in SaaS and [on-prem deployment](/deployments/container/gpu-translation.md).

New to Speechmatics? See our guides on [transcribing a file](/speech-to-text/batch/quickstart.md) or [transcribing in real-time](/speech-to-text/realtime/quickstart.md). Once set up, add the following configuration to enable translation:

```
{
  "type": "transcription",
  "transcription_config": {
    "model": "enhanced",
    "language": "en"
  },
  "translation_config": {
    "target_languages": ["es", "de"],
    "enable_partials": true
  }
}
```

You can configure up to five translation languages at a time.

## Batch output[​](#batch-output "Direct link to Batch output")

The returned JSON will include a new property called `translations`, which contains a list of translated text for each target language requested (using the same [ISO language codes](/speech-to-text/languages.md) as for transcription).

`RetrieveTranscriptResponse`In the API reference: [Get the transcript for a transcription job](/api-ref/batch/get-the-transcript-for-a-transcription-job.md)

* `format`

  `string`

  Speechmatics JSON transcript format version number.

* * `job`

    `JobInfo`
  * `metadata`

    `RecognitionMetadata`
  * `results`

    `RecognitionResult[]`
  * `speakers`

    `SpeakersResultItem[]`

    optional
  * `translations`

    `Record<string, TranslationSentence[]>`

    optional
  * `summary`

    `SummarizationResult`

    optional
  * `sentiment_analysis`

    `SentimentAnalysisResult`

    optional
  * `topics`

    `TopicDetectionResult`

    optional
  * `chapters`

    `AutoChaptersResult`

    optional
  * `audio_events`

    `AudioEventItem[]`

    optional
  * `audio_event_summary`

    `object`

    optional

  - Summary information about an ASR job, to support identification and tracking.

    ▸Show 5 properties

  - `created_at`

    `string<date-time>`

  - The UTC date time the job was created.

  - `data_name`

    `string`

  - Name of data file submitted for job.

  - `duration`

    `integer`≥ 0

  - The data file audio duration (in seconds).

  - `id`

    `string`

  - The unique id assigned to the job.

  - `tracking`

    `TrackingData`

    optional

  - ▸Show 4 properties

  - `job.tracking.``title`

    `string`

    optional

  - The title of the job.

  - `job.tracking.``reference`

    `string`

    optional

  - External system reference.

  - `job.tracking.``tags`

    `string[]`

    optional

  - `job.tracking.``details`

    `object`

    optional

  - Customer-defined JSON structure.

  - Summary information about the output from an ASR job, comprising the job type and configuration parameters used when generating the output.

    ▸Show 12 properties

  - `created_at`

    `string<date-time>`

  - The UTC date time the transcription output was created.

  - `type`

    `JobType`"transcription"

  - `transcription_config`

    `TranscriptionConfig`

    optional

  - ▸Show 19 properties

  - `metadata.transcription_config.``language`

    `string`

  - Language model to process the audio input, normally specified as an ISO language code

  - `metadata.transcription_config.``domain`

    `string`

    optional

  - Request a specialized model based on 'language' but optimized for a particular field, e.g. 'finance' or 'medical'.

  - `metadata.transcription_config.``output_locale`

    `string`

    optional

  - Language locale to be used when generating the transcription output, normally specified as an ISO language code

  - `metadata.transcription_config.``model`

    `string`

    optional

  - Specific model to use in transcription, alias to operating point.

  - `metadata.transcription_config.``language_hints`

    `string[]`

    optional

  - List of languages expected to be present in the audio, specified as ISO language codes. This is used to guide the transcription process, particularly for multilingual audio.

  - `metadata.transcription_config.``language_hints_strict`

    `boolean`

    optional

  - Whether to treat the provided language hints as strict.

  - `metadata.transcription_config.``operating_point`

    `OperatingPoint`"standard""enhanced""melia-1""oak-1"

    optional

  - `metadata.transcription_config.``additional_vocab`

    `object[]`

    optional

  - List of custom words or phrases that should be recognized. Alternative pronunciations can be specified to aid recognition.

    ▸Show 2 properties

  - `metadata.transcription_config.additional_vocab[].``content`

    `string`

  - `metadata.transcription_config.additional_vocab[].``sounds_like`

    `string[]`

    optional

  - `metadata.transcription_config.``punctuation_overrides`

    `object`

    optional

  - Control punctuation settings.

    ▸Show 2 properties

  - `metadata.transcription_config.punctuation_overrides.``sensitivity`

    `number<float>`≥ 0, ≤ 1

    optional

  - Ranges between zero and one. Higher values will produce more punctuation. The default is 0.5.

  - `metadata.transcription_config.punctuation_overrides.``permitted_marks`

    `string[]`

    optional

  - The punctuation marks which the client is prepared to accept in transcription output, or the special value 'all' (the default). Unsupported marks are ignored. This value is used to guide the transcription process.

  - `metadata.transcription_config.``diarization`

    `"none" | "speaker" | "channel"`

    optional

  - Specify whether speaker or channel labels are added to the transcript. The default is `none`.

    * **none**: no speaker or channel labels are added.
    * **speaker**: speaker attribution is performed based on acoustic matching; all input channels are mixed into a single stream for processing.
    * **channel**: multiple input channels are processed individually and collated into a single transcript.

  - `metadata.transcription_config.``channel_diarization_labels`

    `string[]`

    optional

  - Transcript labels to use when using collating separate input channels.

  - `metadata.transcription_config.``enable_entities`

    `boolean`

    optional

  - Include additional 'entity' objects in the transcription results, interleaved with the other types of results. With smart formatting entities (e.g. dates, numbers; Standard and Enhanced models only), the concatenation of these words is represented as a single entity with the concatenated written form present in the 'content' field. The entities contain a 'spoken\_form' field, which can be used in place of the corresponding 'word' type results, in case a spoken form is preferred to a written form. They also contain a 'written\_form', which can be used instead of the entity, if you want a breakdown of the words without spaces. They can still contain non-breaking spaces and other special whitespace characters, as they are considered part of the word for the formatting output. In case of a written\_form, the individual word times are estimated and might not be accurate if the order of the words in the written form does not correspond to the order they were actually spoken (such as 'one hundred million dollars' and '$100 million'). With `entities_config.detect_advanced_entities: true`, Entity Detection is used instead (e.g. names, dates of birth, credit card numbers), and spoken and written forms are not available. On Melia 1 and Oak 1, `enable_entities` is only accepted together with `entities_config.detect_advanced_entities: true`.

  - `metadata.transcription_config.``entities_config`

    `object`

    optional

  - Configuration for Entity Detection.

    ▸Show 1 property

  - `metadata.transcription_config.entities_config.``detect_advanced_entities`

    `boolean`

    optional

  - Must be set together with `enable_entities: true`. When true, Entity Detection is used instead of smart formatting entities: entities such as names, dates of birth and credit card numbers are returned, each with its specific `entity_class` (e.g. 'name\_given', 'dob'). When false or omitted, `enable_entities` returns smart formatting entities, with entity classes such as `cardinal`, `decimal`, `fraction`, `ordinal`, `percentage`, `span` and `measurement` (Standard and Enhanced models only). Spoken and written forms are not available with Entity Detection.

  - `metadata.transcription_config.``enable_redaction`

    `boolean`

    optional

  - PII Redaction: redact Entity Detection entities throughout the transcript. Matching entity values are replaced with a consistent label based on the `entity_class` (e.g. "\[name\_given]"). Must be set together with `redaction_config.entity_classes`. If `enable_entities` is true, `entities_config.detect_advanced_entities` must also be true (PII Redaction relies on Entity Detection); if `enable_entities` is false or omitted, `enable_redaction` can be used on its own. Spoken and written forms are not available when redaction is enabled.

  - `metadata.transcription_config.``redaction_config`

    `object`

    optional

  - Configuration for PII Redaction. Required, and only applied, when `enable_redaction` is true.

    ▸Show 1 property

  - `metadata.transcription_config.redaction_config.``entity_classes`

    `enum[]`≥ 1 itemsunique items

    optional

  - Categories of Entity Detection entities to redact. Each value is either a group or a specific entity type, and groups and entity types can be mixed. Groups: `pii`, `pci` and `health` (personal, payment card and health information), and the regulation-based groups `gdpr`, `gdpr_sensitive`, `hipaa_safe_harbor`, `cpra`, `quebec_privacy_act`, `appi` and `appi_sensitive`. Specific entity types are matched by their `entity_class` (e.g. `name_given`, `dob`, `credit_card`); a general type such as `name` or `location` also covers its more specific types (e.g. `name_given`, `location_city`).

  - `metadata.transcription_config.``max_delay_mode`

    `"fixed" | "flexible"`

    optional

  - Whether or not to enable flexible endpointing and allow the entity to continue to be spoken.

  - `metadata.transcription_config.``audio_filtering_config`

    `object`

    optional

  - Configuration for limiting the transcription of quiet audio.

    ▸Show 1 property

  - `metadata.transcription_config.audio_filtering_config.``volume_threshold`

    `number<float>`≥ 0, ≤ 100

    optional

  - Controls the lower limit of audio volume at which speech and audio events will be transcribed. If the volume limit is very low, then most sound will be passed to the speech recognition engine. Higher numbers will cut out increasing amounts of sound.

  - `metadata.transcription_config.``transcript_filtering_config`

    `object`

    optional

  - Configuration for applying filtering to the transcription

    ▸Show 2 properties

  - `metadata.transcription_config.transcript_filtering_config.``remove_disfluencies`

    `boolean`

    optional

  - If true, words that are identified as disfluencies will be removed from the transcript. If false (default), they are tagged in the transcript as 'disfluency'.

  - `metadata.transcription_config.transcript_filtering_config.``replacements`

    `object[]`

    optional

  - An array of objects defining custom replacements. Each replacement contains a pair of strings: the text to find `from` and the text to replace it with `to`.

    ▸Show 2 properties

  - `metadata.transcription_config.transcript_filtering_config.replacements[].``from`

    `string`

  - `metadata.transcription_config.transcript_filtering_config.replacements[].``to`

    `string`

  - `metadata.transcription_config.``speaker_diarization_config`

    `object`

    optional

  - Configuration for speaker diarization

    ▸Show 4 properties

  - `metadata.transcription_config.speaker_diarization_config.``prefer_current_speaker`

    `boolean`

    optional

  - If true, the algorithm will prefer to stay with the current active speaker if it is a close enough match, even if other speakers may be closer. This is useful for cases where we can flip incorrectly between similar speakers during a single speaker section.

  - `metadata.transcription_config.speaker_diarization_config.``speaker_sensitivity`

    `number<float>`≥ 0, ≤ 1

    optional

  - Controls how sensitive the algorithm is in terms of keeping similar speakers separate, as opposed to combining them into a single speaker. Higher values will typically lead to more speakers, as the degree of difference between speakers in order to allow them to remain distinct will be lower. A lower value for this parameter will conversely guide the algorithm towards being less sensitive in terms of retaining similar speakers, and as such may lead to fewer speakers overall. The default is 0.5.

  - `metadata.transcription_config.speaker_diarization_config.``get_speakers`

    `boolean`

    optional

  - If true, speaker identifiers will be returned at the end of transcript. Not supported by Melia 1 and Oak 1.

  - `metadata.transcription_config.speaker_diarization_config.``speakers`

    `SpeakersInputItem[]`

    optional

  - Use this option to provide speaker labels linked to their speaker identifiers. When passed, the transcription system will tag spoken words in the transcript with the provided speaker labels whenever any of the specified speakers is detected in the audio. A maximum of 50 speakers identifiers across all speakers can be provided. Not supported by Melia 1 and Oak 1.

    ▸Show 2 properties

  - `metadata.transcription_config.speaker_diarization_config.speakers[].``label`

    `string`≥ 1 characters

  - Speaker label, which must not match the format used internally (e.g. S1, S2, etc)

  - `metadata.transcription_config.speaker_diarization_config.speakers[].``speaker_identifiers`

    `Array<string<bytes>>`≥ 1 itemsunique items

  - `translation_errors`

    `TranslationError[]`

    optional

  - List of errors that occurred in the translation stage.

    ▸Show 2 properties

  - `metadata.translation_errors[].``type`

    `"translation_failed" | "unsupported_translation_pair"`

    optional

  - `metadata.translation_errors[].``message`

    `string`

    optional

  - Human readable error message

  - `summarization_errors`

    `SummarizationError[]`

    optional

  - List of errors that occurred in the summarization stage.

    ▸Show 2 properties

  - `metadata.summarization_errors[].``type`

    `"summarization_failed" | "unsupported_language"`

    optional

  - `metadata.summarization_errors[].``message`

    `string`

    optional

  - Human readable error message

  - `sentiment_analysis_errors`

    `SentimentAnalysisError[]`

    optional

  - List of errors that occurred in the sentiment analysis stage.

    ▸Show 2 properties

  - `metadata.sentiment_analysis_errors[].``type`

    `"sentiment_analysis_failed" | "unsupported_language"`

    optional

  - `metadata.sentiment_analysis_errors[].``message`

    `string`

    optional

  - Human readable error message

  - `topic_detection_errors`

    `TopicDetectionError[]`

    optional

  - List of errors that occurred in the topic detection stage.

    ▸Show 2 properties

  - `metadata.topic_detection_errors[].``type`

    `"topic_detection_failed" | "unsupported_list_of_topics" | "unsupported_language"`

    optional

  - `metadata.topic_detection_errors[].``message`

    `string`

    optional

  - Human readable error message

  - `auto_chapters_errors`

    `AutoChaptersResultError[]`

    optional

  - List of errors that occurred in the auto chapters stage.

    ▸Show 2 properties

  - `metadata.auto_chapters_errors[].``type`

    `"auto_chapters_failed" | "unsupported_language"`

    optional

  - `metadata.auto_chapters_errors[].``message`

    `string`

    optional

  - Human readable error message

  - `output_config`

    `OutputConfig`

    optional

  - ▸Show 1 property

  - `metadata.output_config.``srt_overrides`

    `object`

    optional

  - Parameters that override default values of srt conversion. max\_line\_length: sets maximum count of characters per subtitle line including white space. max\_lines: sets maximum count of lines in a subtitle section.

    ▸Show 2 properties

  - `metadata.output_config.srt_overrides.``max_line_length`

    `integer`

    optional

  - `metadata.output_config.srt_overrides.``max_lines`

    `integer`

    optional

  - `language_pack_info`

    `LanguagePackInfo`

    optional

  - Properties of the language pack.

    ▸Show 7 properties

  - `metadata.language_pack_info.``per_language_word_delimiters`

    `Record<string, string>`

    optional

  - Mapping from language codes to their word delimiters

    ▸Show 1 property

  - `metadata.language_pack_info.per_language_word_delimiters``[key: string]`

    `string`

    optional

  - `metadata.language_pack_info.``per_language_writing_direction`

    `Record<string, "left-to-right" | "right-to-left">`

    optional

  - Mapping from languages codes to their writing direction, left-to-right or right-to-left

    ▸Show 1 property

  - `metadata.language_pack_info.per_language_writing_direction``[key: string]`

    `"left-to-right" | "right-to-left"`

    optional

  - `metadata.language_pack_info.``language_description`

    `string`

    optional

  - Full descriptive name of the language, e.g. 'Japanese'.

  - `metadata.language_pack_info.``word_delimiter`

    `string`

  - The character to use to separate words.

  - `metadata.language_pack_info.``writing_direction`

    `"left-to-right" | "right-to-left"`

    optional

  - The direction that words in the language should be written and read in.

  - `metadata.language_pack_info.``itn`

    `boolean`

    optional

  - Whether or not ITN (inverse text normalization) is available for the language pack.

  - `metadata.language_pack_info.``adapted`

    `boolean`

    optional

  - Whether or not language model adaptation has been applied to the language pack.

  - `language_identification`

    `LanguageIdentificationResult`

    optional

  - ▸Show 3 properties

  - `metadata.language_identification.``results`

    `LanguageIdentificationResultItem[]`

    optional

  - ▸Show 3 properties

  - `metadata.language_identification.results[].``alternatives`

    `LanguageIdentificationResultAlternative[]`

    optional

  - ▸Show 2 properties

  - `metadata.language_identification.results[].alternatives[].``language`

    `string`

    optional

  - `metadata.language_identification.results[].alternatives[].``confidence`

    `number`

    optional

  - `metadata.language_identification.results[].``start_time`

    `number`

    optional

  - `metadata.language_identification.results[].``end_time`

    `number`

    optional

  - `metadata.language_identification.``error`

    `enum`"LOW\_CONFIDENCE""UNEXPECTED\_LANGUAGE""NO\_SPEECH""FILE\_UNREADABLE""OTHER"

    optional

  - `metadata.language_identification.``message`

    `string`

    optional

  - `orchestrator_version`

    `string`

    optional

  - Orchestrator version in PEP 440 Format or set to 'version\_not\_found' as default.

  - An ASR job output item. The primary item types are `word` and `punctuation`. Other item types may be present, for example to provide semantic information of different forms.

    ▸Show 11 properties

  - `channel`

    `string`

    optional

  - `start_time`

    `number<float>`

  - `end_time`

    `number<float>`

  - `volume`

    `number<float>`≥ 0, ≤ 100

    optional

  - An indication of the volume of audio across the time period the word was spoken.

  - `is_eos`

    `boolean`

    optional

  - Whether the punctuation mark is an end of sentence character. Only applies to punctuation marks.

  - `type`

    `"word" | "punctuation" | "entity"`

  - New types of items may appear without being requested; unrecognized item types can be ignored.

  - `written_form`

    `WrittenFormRecognitionResult[]`

    optional

  - A WrittenFormRecognitionResult describes a simple object which consists solely of 'word' type entries with a start and end time. It can occur only inside the written\_form property of a full RecognitionResult'

    ▸Show 4 properties

  - `results[].written_form[].``alternatives`

    `RecognitionAlternative[]`

  - List of possible job output item values, ordered by likelihood.

    ▸Show 6 properties

  - `results[].written_form[].alternatives[].``content`

    `string`

  - `results[].written_form[].alternatives[].``confidence`

    `number<float>`

  - `results[].written_form[].alternatives[].``language`

    `string`

  - `results[].written_form[].alternatives[].``display`

    `RecognitionDisplay`

    optional

  - ▸Show 1 property

  - `results[].written_form[].alternatives[].display.``direction`

    `"ltr" | "rtl"`

  - `results[].written_form[].alternatives[].``speaker`

    `string`

    optional

  - `results[].written_form[].alternatives[].``tags`

    `string[]`

    optional

  - `results[].written_form[].``end_time`

    `number<float>`

  - `results[].written_form[].``start_time`

    `number<float>`

  - `results[].written_form[].``type`

    `"word"`

  - What kind of object this is. See #/Definitions/RecognitionResult for definitions of the enums.

  - `spoken_form`

    `SpokenFormRecognitionResult[]`

    optional

  - A SpokenFormRecognitionResult describes a simple object which consists solely of 'word' or 'punctuation' type entries with a start and end time. It can occur only inside the spoken\_form property of a full 'RecognitionResult'

    ▸Show 4 properties

  - `results[].spoken_form[].``alternatives`

    `RecognitionAlternative[]`

  - List of possible job output item values, ordered by likelihood.

    ▸Show 6 properties

  - `results[].spoken_form[].alternatives[].``content`

    `string`

  - `results[].spoken_form[].alternatives[].``confidence`

    `number<float>`

  - `results[].spoken_form[].alternatives[].``language`

    `string`

  - `results[].spoken_form[].alternatives[].``display`

    `RecognitionDisplay`

    optional

  - ▸Show 1 property

  - `results[].spoken_form[].alternatives[].display.``direction`

    `"ltr" | "rtl"`

  - `results[].spoken_form[].alternatives[].``speaker`

    `string`

    optional

  - `results[].spoken_form[].alternatives[].``tags`

    `string[]`

    optional

  - `results[].spoken_form[].``end_time`

    `number<float>`

  - `results[].spoken_form[].``start_time`

    `number<float>`

  - `results[].spoken_form[].``type`

    `"word" | "punctuation"`

  - What kind of object this is. See #/Definitions/RecognitionResult for definitions of the enums.

  - `entity_class`

    `string`

    optional

  - For 'entity' results only, the class the entity has been formatted as, e.g. 'date', 'money', 'number' with smart formatting entities, or the specific Entity Detection class (e.g. 'name\_given', 'dob') with Entity Detection or PII Redaction.

  - `alternatives`

    `RecognitionAlternative[]`

    optional

  - List of possible job output item values, ordered by likelihood.

    ▸Show 6 properties

  - `results[].alternatives[].``content`

    `string`

  - `results[].alternatives[].``confidence`

    `number<float>`

  - `results[].alternatives[].``language`

    `string`

  - `results[].alternatives[].``display`

    `RecognitionDisplay`

    optional

  - ▸Show 1 property

  - `results[].alternatives[].display.``direction`

    `"ltr" | "rtl"`

  - `results[].alternatives[].``speaker`

    `string`

    optional

  - `results[].alternatives[].``tags`

    `string[]`

    optional

  - `attaches_to`

    `enum`"previous""next""both""none"

    optional

  - Attachment direction of the punctuation mark. This only applies to punctuation marks. This information can be used to produce a well-formed text representation by placing the `word_delimiter` from `language_pack_info` on the correct side of the punctuation mark.

  - List of unique speaker identifiers detected in the transcript.

    ▸Show 2 properties

  - `label`

    `string`≥ 1 characters

  - Speaker label.

  - `speaker_identifiers`

    `Array<string<bytes>>`≥ 1 itemsunique items

  - Translations of the transcript into other languages. It is a map of ISO language codes to arrays of translated sentences. Configured using `translation_config`.

    ▾Hide 1 property

  - `[key: string]`

    `TranslationSentence[]`

    optional

  - ▾Hide 5 properties

  - `translations[key: string][].``start_time`

    `number<float>`

    optional

  - `translations[key: string][].``end_time`

    `number<float>`

    optional

  - `translations[key: string][].``content`

    `string`

    optional

  - `translations[key: string][].``speaker`

    `string`

    optional

  - `translations[key: string][].``channel`

    `string`

    optional

  - Summary of the transcript, configured using `summarization_config`.

    ▸Show 1 property

  - `content`

    `string`

    optional

  - The main object that holds sentiment analysis data.

    ▸Show 1 property

  - `sentiment_analysis`

    `object`

    optional

  - Holds the detailed sentiment analysis information.

    ▸Show 2 properties

  - `sentiment_analysis.sentiment_analysis.``segments`

    `SentimentSegment[]`

    optional

  - An array of objects that represent a segment of text and its associated sentiment.

    ▸Show 7 properties

  - `sentiment_analysis.sentiment_analysis.segments[].``text`

    `string`

    optional

  - Represents the transcript of the analyzed segment

  - `sentiment_analysis.sentiment_analysis.segments[].``sentiment`

    `string`

    optional

  - The assigned sentiment to the segment, which can be positive, neutral or negative

  - `sentiment_analysis.sentiment_analysis.segments[].``start_time`

    `number<float>`

    optional

  - The timestamp corresponding to the beginning of the transcription segment

  - `sentiment_analysis.sentiment_analysis.segments[].``end_time`

    `number<float>`

    optional

  - The timestamp corresponding to the end of the transcription segment

  - `sentiment_analysis.sentiment_analysis.segments[].``speaker`

    `string`

    optional

  - The speaker label for the segment, if speaker diarization is enabled

  - `sentiment_analysis.sentiment_analysis.segments[].``channel`

    `string`

    optional

  - The channel label for the segment, if channel diarization is enabled

  - `sentiment_analysis.sentiment_analysis.segments[].``confidence`

    `number<float>`

    optional

  - A confidence score in the range of 0-1, indicating the model's certainty in the predicted sentiment,

  - `sentiment_analysis.sentiment_analysis.``summary`

    `SentimentSummary`

    optional

  - Holds overall sentiment information, as well as detailed per-speaker and per-channel sentiment data.

    ▸Show 3 properties

  - `sentiment_analysis.sentiment_analysis.summary.``overall`

    `SentimentSummaryDetail`

    optional

  - Holds the count of sentiment information grouped by positive, neutral and negative.

    ▸Show 3 properties

  - `sentiment_analysis.sentiment_analysis.summary.overall.``positive_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.overall.``negative_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.overall.``neutral_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.``speakers`

    `SentimentSpeakerSummary[]`

    optional

  - An array of objects that represent sentiment data for a specific speaker.

    ▸Show 4 properties

  - `sentiment_analysis.sentiment_analysis.summary.speakers[].``speaker`

    `string`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.speakers[].``positive_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.speakers[].``negative_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.speakers[].``neutral_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.``channels`

    `SentimentChannelSummary[]`

    optional

  - An array of objects that represent sentiment data for a specific channel.

    ▸Show 4 properties

  - `sentiment_analysis.sentiment_analysis.summary.channels[].``channel`

    `string`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.channels[].``positive_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.channels[].``negative_count`

    `integer`

    optional

  - `sentiment_analysis.sentiment_analysis.summary.channels[].``neutral_count`

    `integer`

    optional

  - Main object that holds topic detection results.

    ▸Show 2 properties

  - `segments`

    `TopicDetectionSegment[]`

    optional

  - An array of objects that represent a segment of text and its associated topic information.

    ▸Show 4 properties

  - `topics.segments[].``text`

    `string`

    optional

  - `topics.segments[].``start_time`

    `number<float>`

    optional

  - `topics.segments[].``end_time`

    `number<float>`

    optional

  - `topics.segments[].``topics`

    `TopicDetectionSegmentTopic[]`

    optional

  - Represents a topic and its associated information.

    ▸Show 1 property

  - `topics.segments[].topics[].``topic`

    `string`

    optional

  - `summary`

    `TopicDetectionSummary`

    optional

  - Holds overall information on the topics detected.

    ▸Show 1 property

  - `topics.summary.``overall`

    `TopicDetectionSummaryOverall`

    optional

  - Holds the count of topics detected.

    ▸Show 1 property

  - `topics.summary.overall``[key: string]`

    `integer`

    optional

  - An array of objects that represent summarized chapters of the transcript

    ▸Show 4 properties

  - `title`

    `string`

    optional

  - The auto-generated title for the chapter

  - `summary`

    `string`

    optional

  - An auto-generated paragraph-style, short summary of the chapter

  - `start_time`

    `number`

    optional

  - The start time of the chapter in the audio file

  - `end_time`

    `number`

    optional

  - Timestamped audio events, only set if `audio_events_config` is in the config

    ▸Show 5 properties

  - `type`

    `string`

    optional

  - Kind of audio event. E.g. music

  - `start_time`

    `number<float>`

    optional

  - Time (in seconds) at which the audio event starts

  - `end_time`

    `number<float>`

    optional

  - Time (in seconds) at which the audio event ends

  - `confidence`

    `number<float>`

    optional

  - Prediction confidence associated with this event

  - `channel`

    `string`

    optional

  - Input channel this event occurred on

  - Summary statistics per event type, keyed by `type`, e.g. music

    ▸Show 2 properties

  - `overall`

    `AudioEventSummary`

    optional

  - ▸Show 1 property

  - `audio_event_summary.overall``[key: string]`

    `AudioEventSummaryItem`

    optional

  - Summary statistics for this audio event type

    ▸Show 2 properties

  - `audio_event_summary.overall[key: string].``total_duration`

    `number<float>`

    optional

  - Total duration (in seconds) of all audio events of this type

  - `audio_event_summary.overall[key: string].``count`

    `number`

    optional

  - Number of events of this type

  - `channels`

    `Record<string, AudioEventSummary>`

    optional

  - Summary keyed by channel, only set if channel diarization is enabled

    ▸Show 1 property

  - `audio_event_summary.channels``[key: string]`

    `AudioEventSummary`

    optional

  - ▸Show 1 property

  - `audio_event_summary.channels[key: string]``[key: string]`

    `AudioEventSummaryItem`

    optional

  - Summary statistics for this audio event type

    ▸Show 2 properties

  - `audio_event_summary.channels[key: string][key: string].``total_duration`

    `number<float>`

    optional

  - Total duration (in seconds) of all audio events of this type

  - `audio_event_summary.channels[key: string][key: string].``count`

    `number`

    optional

  - Number of events of this type

An example of the response is below:

```
{
    "format": "2.9",
    "job": {
        "created_at": "2023-01-23T19:31:19.354Z",
        "data_name": "example.wav",
        "duration": 15,
        "id": "ggqjaazkqf"
    },
    "metadata": {
        "created_at": "2023-01-23T19:31:44.766Z",
        "type": "transcription",
        "transcription_config": {
            "language": "en",
            "diarization": "speaker"
        },
        "translation_config": {
            "target_languages": [
                "es"
            ]
        }
    },
    "results": [
        {
            "start_time": 0.78,
            "end_time": 1.32,
            "type": "word",
            "alternatives": [
                {
                    "content": "Welcome",
                    "confidence": 1.0,
                    "language": "en",
                    "speaker": "S1"
                }
            ]
        },
        ...
    ],
    "translations": {
        "es": [
            {
                "start_time": 0.78,
                "end_time": 2.58,
                "content": "Bienvenidos a Speechmatics.",
                "speaker": "S1"
            },
            {
                "start_time": 3.0,
                "end_time": 7.94,
                "content": "Esperamos que tengas un gran día.",
                "speaker": "S1"
            },
            ...
        ]
      }
}
```

## Realtime output[​](#realtime-output "Direct link to Realtime output")

Realtime provides a stream of translation messages per language requested. Translation messages will arrive after transcription messages, but won't delay transcription. Realtime translations have the following schema:

`AddTranslation`In the API reference: [AddTranslation](/api-ref/realtime-transcription-websocket.md#add-translation)

* * `message`

    `"AddTranslation"`
  * `format`

    `string`

    optional

  Speechmatics JSON output format version number.

* `language`

  `string`

  Language translation relates to given as an ISO language code.

* `results`

  `TranslatedSentence[]`

  * ▸Show 4 properties

  * `content`

    `string`

  * `start_time`

    `number<float>`

  * The start time (in seconds) of the original transcribed audio segment

  * `end_time`

    `number<float>`

  * The end time (in seconds) of the original transcribed audio segment

  * `speaker`

    `string`

    optional

  * The speaker that uttered the speech if speaker diarization is enabled

Translations arrive as lower latency partial results and higher latency, more accurate finals.

### Partials[​](#partials "Direct link to Partials")

Partial translations typically correspond to unfinished sentences and have lower latency than final translations. By default, only final translations are produced. Enable partials using the `enable_partials` property in `translation_config` for the session. For example:

```
{
  "format": "2.9",
  "message": "AddPartialTranslation",
  "language": "es",
  "results": [
    {
      "start_time": 5.45999987795949,
      "end_time": 5.889999870583415,
      "content": "Bienvenidos a",
      "speaker": "S1"
    }
  ]
}
```

### Finals[​](#finals "Direct link to Finals")

Final translations are the most accurate and complete translations, usually at the end of a sentence. These translations are considered final and will not be updated afterwards. For example:

```
{
  "format": "2.9",
  "message": "AddTranslation",
  "language": "es",
  "results": [
    {
      "start_time": 5.45999987795949,
      "end_time": 6.189999870583415,
      "content": "Bienvenidos a Speechmatics.",
      "speaker": "S1"
    }
  ]
}
```

## Examples[​](#examples "Direct link to Examples")

Batch TranslationBatch TranslationRealtime TranslationRealtime Translation

Python client example to translate a file for batch.

```
from speechmatics.models import ConnectionSettings
from speechmatics.batch_client import BatchClient
from httpx import HTTPStatusError

API_KEY = "YOUR_API_KEY"
PATH_TO_FILE = "example.wav"
LANGUAGE = "en" # Transcription language
TRANSLATION_LANGUAGES = ["es","de"]

settings = ConnectionSettings(
    url="https://eu1.asr.api.speechmatics.com/v2",
    auth_token=API_KEY,
)

# Define transcription parameters
conf = {
    "type": "transcription",
    "transcription_config": {
        "language": LANGUAGE,
        "model": "enhanced"
    },
    "translation_config": {
        "target_languages":TRANSLATION_LANGUAGES
    }
}

# Open the client using a context manager
with BatchClient(settings) as client:
    try:
        job_id = client.submit_job(
            audio=PATH_TO_FILE,
            transcription_config=conf,
        )
        print(f'job {job_id} submitted successfully, waiting for transcript')

        # Note that in production, you should set up notifications instead of polling.
        # Notifications are described here: https://docs.speechmatics.com/features-other/notifications
        transcript = client.wait_for_completion(job_id, transcription_format='json-v2')
        for language in TRANSLATION_LANGUAGES:
          # Print the translation for each language from the JSON
          print(f"Translation for {language}")
          translation = ""
          for translated_segment in transcript["translations"][language]:
              translation += translated_segment["content"] + " "
          print(translation)
    except HTTPStatusError as e:
        if e.response.status_code == 401:
            print('Invalid API key - Check your API_KEY at the top of the code!')
        elif e.response.status_code == 400:
            print(e.response.json()['detail'])
        else:
            raise e
```

Python client example to translate a file in real-time, see [here](/speech-to-text/realtime/quickstart.md) for more examples of Realtime Transcription

```
import speechmatics
from httpx import HTTPStatusError

API_KEY = "YOUR_API_KEY"
PATH_TO_FILE = "example.wav"
LANGUAGE = "en" # Transcription language
TRANSLATION_LANGUAGES = ["es","de"]
CONNECTION_URL = f"wss://eu.rt.speechmatics.com/v2/{LANGUAGE}"

# Create a transcription client
ws = speechmatics.client.WebsocketClient(
    speechmatics.models.ConnectionSettings(
        url=CONNECTION_URL,
        auth_token=API_KEY,
    )
)

# Define an event handler to print the translations
def print_translation(msg):
    msg_type="Final"
    if msg['message'] == "AddPartialTranslation":
        msg_type="Partial"

    language = msg['language'] # language for translation message
    translations = []
    for translation_segment in msg['results']:
        translations.append(translation_segment['content'])

    translation = " ".join(translations).strip()
    print(f"{msg_type} translation for {language}: {translation}")

# Register the event handler for partial translation
ws.add_event_handler(
    event_name=speechmatics.models.ServerMessageType.AddPartialTranslation,
    event_handler=print_translation,
)

# Register the event handler for full translation
ws.add_event_handler(
    event_name=speechmatics.models.ServerMessageType.AddTranslation,
    event_handler=print_translation,
)

settings = speechmatics.models.AudioSettings()

# Define transcription parameters with translation
# Full list of parameters described here: https://speechmatics.github.io/speechmatics-python/models

translation_config = speechmatics.models.RTTranslationConfig(
    target_languages=TRANSLATION_LANGUAGES,
    #enable_partials=True # Optional argument to provide translation of partial sentences
)

transcription_config = speechmatics.models.TranscriptionConfig(
    model="enhanced",
    language=LANGUAGE,
    translation_config=translation_config
)

print("Starting transcription (type Ctrl-C to stop):")
with open(PATH_TO_FILE, 'rb') as fd:
    try:
        ws.run_synchronously(fd, transcription_config, settings)
    except KeyboardInterrupt:
        print("\nTranscription stopped.")
    except HTTPStatusError as e:
        if e.response.status_code == 401:
            print('Invalid API key - Check your API_KEY at the top of the code!')
        else:
            raise e
```

## Languages[​](#languages "Direct link to Languages")

The following languages can be translated to and from **English** in realtime and batch:

* Bulgarian (bg)
* Catalan (ca)
* Mandarin (cmn)
* Czech (cs)
* Danish (da)
* German (de)
* Greek (el)
* Spanish (es)
* Estonian (et)
* Finnish (fi)
* French (fr)
* Galician (gl)
* Hindi (hi)
* Croatian (hr)
* Hungarian (hu)
* Indonesian (id)
* Italian (it)
* Japanese (ja)
* Korean (ko)
* Lithuanian (lt)
* Latvian (lv)
* Malay (ms)
* Dutch (nl)
* Norwegian (no)
* Polish (pl)
* Portuguese (pt)
* Romanian (ro)
* Russian (ru)
* Slovakian (sk)
* Slovenian (sl)
* Swedish (sv)
* Turkish (tr)
* Ukrainian (uk)
* Vietnamese (vi)

In batch, you can also translate from Norwegian Bokmål to Nynorsk.

## Best practices[​](#best-practices "Direct link to Best practices")

Follow these guidelines to achieve optimal translation results:

* **Use the enhanced model** — Higher transcription accuracy directly leads to better translations
* **Keep punctuation enabled** — Maintain all [punctuation settings](/speech-to-text/formatting.md#punctuation) at default levels for optimal translation quality
* **Consider processing times** — Each additional target language increases processing time in batch jobs
* **Plan for connection closing** — Realtime sessions may have a 5-second delay when finalizing translations

Be aware of these limitations:

* **Language limit** — Maximum 5 target languages per transcription
* **Format restrictions** — Only JSON format includes translations (text and SRT formats contain source language only)
* **Reduced metadata** — Certain features (timestamps, confidence scores, word tagging, and regional spelling) are only available in the original language

## Next Steps[​](#next-steps "Direct link to Next Steps")

* Visit the [Speechmatics Academy](https://github.com/speechmatics/speechmatics-academy/tree/main/basics/05-translation) to learn how to use translation in your projects.
* [Try the portal](https://portal.speechmatics.com/) to see how translation works with your own audio.
* Use [diarization](/speech-to-text/features/diarization.md) to enhance your translations with speaker information.
