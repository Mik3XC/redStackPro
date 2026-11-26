# Casino GREKO federation

The `Defense · Casino GREKO federation` blueprint translates the user-supplied analysis of Premise Works' *The House That Watches Back* into compiler contracts. GREKO is not represented as a single omniscient node. It is a federation of components whose authority and trust boundaries remain visible.

## Five planes

- **Service:** DNS, load balancing, and casino application services.
- **Event:** physical-event fixture, controller, MQTT gateway, RabbitMQ work queues, Kafka durable topics, consumers, and weak-feature observers.
- **Storage:** primary/replica data services, distributed storage, and the settlement boundary.
- **Recovery:** offsite backup, warm DR, and an isolated restore-test environment.
- **Identity & control:** canonical Master State, deterministic Drift Engine, QA review, PKI, a three-member quorum, and external fencing.

## Compile-time invariants

- Vision and behavioral analytics must emit `weak_feature`, never `verdict`.
- Weak-feature nodes cannot directly trigger an irreversible action.
- Any irreversible action requires a separate QA `authorizes` edge.
- The Drift Engine must compare against a Master State contract.
- Quorum members require an odd, three-or-more-member group, peer relationships, and external fencing.
- Identity/control components require explicit CIDRs and an independent trust domain.
- A backup without a `restore_test` edge produces a visible warning.

RabbitMQ's own quorum-queue guidance recommends an odd member count and treats three members as the practical default for many deployments. RedStackPro applies that resilience principle to the modeled control quorum; it does not configure or contact RabbitMQ.

## Generated contracts

Compiling the topology emits:

- `greko/FEDERATION.md` — plane membership and directed contracts.
- `greko/master-state-contract.json` — canonical authorities and explicit proof that no live comparison or fencing occurred.
- `greko/RECOVERY-CONTRACT.md` — modeled backup-to-restore-test evidence.

Compiling it with `scenarios/casino-settlement-manipulation.json` also emits `CYBER-KILL-CHAIN-FLOW.md`, `PURPLE-BRIEFING.md`, an ATT&CK Navigator layer, and synthetic detection contracts. All outputs remain review-only.

## Source boundary

- [Premise Works — The House That Watches Back](https://premiseworks.blogspot.com/2026/09/the-house-that-watches-back.html)
- [RabbitMQ quorum queues](https://www.rabbitmq.com/docs/quorum-queues)
