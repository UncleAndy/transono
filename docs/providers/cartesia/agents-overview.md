# Managed Agents
Source: https://docs.cartesia.ai/agents/introduction

Create and run realtime voice agents with Cartesia.

Cartesia Managed Agents helps you deploy realtime voice agents with ultra-low latency and industry-leading accuracy. Built on best-in-class speech models, it handles listening, turn-taking, interruptions, tool calls, and knowledge retrieval around the LLM of your choice.

Create and test an agent in the [Playground](https://play.cartesia.ai/agents), or manage the same agents through the [API](/api-reference/agents/create). When you create an agent, the response returns its ID in the `id` field, such as `agent_Fo7pKNBUwLZxrTd6jvhpaE`. Other endpoints call this ID `agent_id`. Reuse this ID for new conversations instead of creating the agent again. Continue using it after restarting the browser, mobile app, or server that connects users to the agent.

During a WebSocket conversation, the connected browser, mobile app, or server uses a live two-way connection to stream audio with Cartesia. For phone calls, telephony connects the agent to the phone network instead.

You can give a voice agent three kinds of tools. See [Tools](/agents/tools) for details. System tools are built-in actions that Cartesia handles, such as ending a call. Webhook tools send requests over the web from Cartesia to your server. Client tools are functions that the connected browser, mobile app, or server runs at Cartesia's request.

## Create your first agent

**1. Create the agent**

In the [Playground](https://play.cartesia.ai/agents), click **Create New**, then pick a template, such as Customer support, or choose **Start from scratch**.

![Agents page in the Playground with an arrow pointing to the Create New button](https://mintcdn.com/cartesia-2650f86a/GGVNHOGYgfjDTt_j/assets/images/agents/first-agent-create.png?fit=max\&auto=format\&n=GGVNHOGYgfjDTt_j\&q=85\&s=d44ed989e8288033db3a74d2d093c4b6)

**2. Write the instructions**

Type the **System prompt** and the **Introduction**, the first thing the agent says, directly in their fields, or click **Edit with AI** to draft or revise them.

![Configuration page with arrows pointing to the Introduction and System prompt fields and the Edit with AI button](https://mintcdn.com/cartesia-2650f86a/GGVNHOGYgfjDTt_j/assets/images/agents/first-agent-instructions.png?fit=max\&auto=format\&n=GGVNHOGYgfjDTt_j\&q=85\&s=f04d396a1b73c12dc151f6d43c633133)

**3. Test it**

Click **Preview** to talk to the agent in your browser and test your changes before you publish.

![Configuration page with an arrow pointing to the Preview button](https://mintcdn.com/cartesia-2650f86a/GGVNHOGYgfjDTt_j/assets/images/agents/first-agent-preview.png?fit=max\&auto=format\&n=GGVNHOGYgfjDTt_j\&q=85\&s=f8085b1c6a7d708682e3e2502e3baf97)

**4. Publish**

Click **Publish** and review the listed changes. Phone calls and API sessions use the published version.

![Configuration page with an arrow pointing to the Publish button](https://mintcdn.com/cartesia-2650f86a/GGVNHOGYgfjDTt_j/assets/images/agents/first-agent-publish.png?fit=max\&auto=format\&n=GGVNHOGYgfjDTt_j\&q=85\&s=1cbb349b1679c106ce7592cb5391d2b1)

## Explore

> [card] [Agent configuration](/agents/configuration)
>
> Set instructions, language, voice, and audio behavior.

> [card] [Managed LLMs](/agents/models)
>
> Choose an LLM and generation settings.

> [card] [Tools](/agents/tools)
>
> Add built-in actions, webhook tools, and client functions.

> [card] [Versions](/agents/configuration#versions)
>
> Inspect configuration history and restore an earlier version.

> [card] [Audio integration](/line/integrations/overview)
>
> Stream audio from an application or connect a phone number.

> [card] [Evaluations](/line/evaluations/metrics)
>
> Measure call quality with built-in and custom metrics.


