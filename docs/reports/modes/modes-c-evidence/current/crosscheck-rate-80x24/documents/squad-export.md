<!-- Squad /export · complete transcript and evidence. For the shareable result, run /save. -->
# Squad transcript

### Crosscheck preflight · version 1

## me · 01a238b8-72a4-77ef-89a2-859ef4464526

Keep jobs in a bounded queue. Authenticate requests. Retain daily backups.

## CROSSCHECK · 01a238b8-72a6-71c1-98fc-bd8ca6875695

Plan version 1

Keep jobs in a bounded queue. Authenticate requests. Retain daily backups.

Goal: Prevent data loss and recover failed jobs.

12 normal calls; 26 reserved attempts; extraction false.

### Crosscheck waiting for participants · version 2

### Crosscheck inventorying · version 3

### Crosscheck inventorying · version 4

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-72cc-7134-83c0-6e5aeb8ff6fd · attempt 1

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-72cc-7134-83c0-6e5aeb8ff6fd · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Call failure details · member0 · attempt 2

Code: PROVIDER_ERROR (HTTP 429)
The model could not finish this step (HTTP 429): OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Provider diagnostic · member0 · work 01a238b8-72cc-7134-83c0-6e5aeb8ff6fd · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

### Inventory · member1 · dependencies

- local0: "dependencies" case 0 — An explicit obligation
- local1: "dependencies" case 1 — An explicit obligation
- local2: "dependencies" case 2 — An explicit obligation
### Inventory · member2 · failure states

- local0: "failure_states" case 0 — An explicit obligation
- local1: "failure_states" case 1 — An explicit obligation
- local2: "failure_states" case 2 — An explicit obligation
### Inventory · perplexity · stakeholders

- local0: "stakeholders" case 0 — An explicit obligation
- local1: "stakeholders" case 1 — An explicit obligation
- local2: "stakeholders" case 2 — An explicit obligation
### Crosscheck building grid · version 5

### Crosscheck building grid · version 6

## Notice

each model has up to 5 min
Each attempt: up to 300 s total; first visible output within 300 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

### Grid v1 · 36 retained · 0 omitted by 200-cell cap

- Normalized n0-0 · dependencies: "dependencies" case 0 · sources local0
- Normalized n0-1 · dependencies: "dependencies" case 1 · sources local1
- Normalized n0-2 · dependencies: "dependencies" case 2 · sources local2
- Normalized n1-0 · failure states: "failure_states" case 0 · sources local0
- Normalized n1-1 · failure states: "failure_states" case 1 · sources local1
- Normalized n1-2 · failure states: "failure_states" case 2 · sources local2
- Normalized n2-0 · stakeholders: "stakeholders" case 0 · sources local0
- Normalized n2-1 · stakeholders: "stakeholders" case 1 · sources local1
- Normalized n2-2 · stakeholders: "stakeholders" case 2 · sources local2
- a1cd6a13-7eb5-4b3a-8164-d527b702ed12 · pair:n0-0+n1-0 · "dependencies" case 0, "failure_states" case 0 · reviewer member0 · contributors member1, member2
- 8c2c11d3-6937-4ccf-ad3e-313bb2ed5c32 · pair:n0-0+n1-1 · "dependencies" case 0, "failure_states" case 1 · reviewer perplexity · contributors member1, member2
- 878bbed0-b3fd-4d91-9ac6-dd1a7cb41795 · pair:n0-0+n1-2 · "dependencies" case 0, "failure_states" case 2 · reviewer perplexity · contributors member1, member2
- 704772ca-1e59-4ca3-b66a-f96b98a77c95 · pair:n0-0+n2-0 · "dependencies" case 0, "stakeholders" case 0 · reviewer member2 · contributors member1, perplexity
- 6dba1780-8781-4b58-a4ae-28528f94bc34 · pair:n0-0+n2-1 · "dependencies" case 0, "stakeholders" case 1 · reviewer member0 · contributors member1, perplexity
- 418bc661-e9e9-4611-9401-5a0a9400a36b · pair:n0-0+n2-2 · "dependencies" case 0, "stakeholders" case 2 · reviewer member2 · contributors member1, perplexity
- a2b8f4ae-5651-4b5f-a743-9a62c0fdc4ac · pair:n0-1+n1-0 · "dependencies" case 1, "failure_states" case 0 · reviewer member0 · contributors member1, member2
- d50229b6-feda-4eec-a032-8fe8f48ba082 · pair:n0-1+n1-1 · "dependencies" case 1, "failure_states" case 1 · reviewer perplexity · contributors member1, member2
- 09069a8a-aa9a-498a-9024-e47d783a908a · pair:n0-1+n1-2 · "dependencies" case 1, "failure_states" case 2 · reviewer member0 · contributors member1, member2
- e529a6ed-81e7-463c-8a0f-a282c5fe274f · pair:n0-1+n2-0 · "dependencies" case 1, "stakeholders" case 0 · reviewer member2 · contributors member1, perplexity
- a0480865-4963-4d1b-a822-a922799cfb8a · pair:n0-1+n2-1 · "dependencies" case 1, "stakeholders" case 1 · reviewer member2 · contributors member1, perplexity
- b0dffc23-9747-45be-a042-b19c80b186e7 · pair:n0-1+n2-2 · "dependencies" case 1, "stakeholders" case 2 · reviewer member2 · contributors member1, perplexity
- d4d59dda-9e4b-4082-b43f-0fc556744fe9 · pair:n0-2+n1-0 · "dependencies" case 2, "failure_states" case 0 · reviewer perplexity · contributors member1, member2
- 42ebdb3f-de5e-48e0-806f-2173e6e8d571 · pair:n0-2+n1-1 · "dependencies" case 2, "failure_states" case 1 · reviewer member0 · contributors member1, member2
- 8e687b07-be59-4f27-8ee5-edf7ab87b155 · pair:n0-2+n1-2 · "dependencies" case 2, "failure_states" case 2 · reviewer perplexity · contributors member1, member2
- 73c5b5d2-cca2-4ecd-9b20-e47fd6c8b794 · pair:n0-2+n2-0 · "dependencies" case 2, "stakeholders" case 0 · reviewer member2 · contributors member1, perplexity
- 96427ed8-7a30-4873-8bf4-75ba30451648 · pair:n0-2+n2-1 · "dependencies" case 2, "stakeholders" case 1 · reviewer member0 · contributors member1, perplexity
- d598f1fa-0591-48c8-8413-71346673a017 · pair:n0-2+n2-2 · "dependencies" case 2, "stakeholders" case 2 · reviewer member2 · contributors member1, perplexity
- 95875b94-93de-4855-aaed-576aa82e75f6 · pair:n1-0+n2-0 · "failure_states" case 0, "stakeholders" case 0 · reviewer member1 · contributors member2, perplexity
- d01784dc-8849-4f1d-bf8c-2c908d1c644e · pair:n1-0+n2-1 · "failure_states" case 0, "stakeholders" case 1 · reviewer member1 · contributors member2, perplexity
- 328ad6e5-f71c-4ee4-96af-39177623fb52 · pair:n1-0+n2-2 · "failure_states" case 0, "stakeholders" case 2 · reviewer member1 · contributors member2, perplexity
- bf1c6d14-0df6-41f2-afac-d09f0fba1c87 · pair:n1-1+n2-0 · "failure_states" case 1, "stakeholders" case 0 · reviewer member1 · contributors member2, perplexity
- 25a4d096-3ea9-43e2-9f55-b08912d95984 · pair:n1-1+n2-1 · "failure_states" case 1, "stakeholders" case 1 · reviewer member1 · contributors member2, perplexity
- cc340090-2cb2-4750-90fa-7820910d9739 · pair:n1-1+n2-2 · "failure_states" case 1, "stakeholders" case 2 · reviewer member1 · contributors member2, perplexity
- bc4820e9-dd1d-433c-83dd-b8c86baf0583 · pair:n1-2+n2-0 · "failure_states" case 2, "stakeholders" case 0 · reviewer member1 · contributors member2, perplexity
- 3537d18a-1ace-4470-84a1-ba1116415e7d · pair:n1-2+n2-1 · "failure_states" case 2, "stakeholders" case 1 · reviewer member0 · contributors member2, perplexity
- 8f39b708-f826-425e-ae6b-b411975f4b02 · pair:n1-2+n2-2 · "failure_states" case 2, "stakeholders" case 2 · reviewer member1 · contributors member2, perplexity
- 10e0c886-eb5d-4281-b27e-dd9a175aa59f · single:n0-0 · "dependencies" case 0 · reviewer perplexity · contributors member1
- ad2ebba7-ea3f-497a-a5a7-d3201134c70c · single:n0-1 · "dependencies" case 1 · reviewer perplexity · contributors member1
- 68221f20-ae26-40cf-981b-ceb770914559 · single:n0-2 · "dependencies" case 2 · reviewer member2 · contributors member1
- 212b9085-2483-4466-98d2-727d7a1ba4b9 · single:n1-0 · "failure_states" case 0 · reviewer member0 · contributors member2
- 3f943b3e-4025-4f1a-9c85-8375028d1437 · single:n1-1 · "failure_states" case 1 · reviewer perplexity · contributors member2
- 05cdeeca-9be8-42f8-a596-86a011a257ae · single:n1-2 · "failure_states" case 2 · reviewer perplexity · contributors member2
- 29b5d94b-6976-430a-9759-4753fd8e835a · single:n2-0 · "stakeholders" case 0 · reviewer member0 · contributors perplexity
- 278aec4f-beca-4be2-906c-1a7d143fd965 · single:n2-1 · "stakeholders" case 1 · reviewer member1 · contributors perplexity
- cf5cc96f-f200-479d-87c0-dfde7e1fe84b · single:n2-2 · "stakeholders" case 2 · reviewer member2 · contributors perplexity
### Crosscheck reviewing · version 7

### Crosscheck reviewing · version 8

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-8edd-74bc-84b1-7c2b9b3fbf79 · attempt 1

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-8edd-74bc-84b1-7c2b9b3fbf79 · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Call failure details · member0 · attempt 2

Code: PROVIDER_ERROR (HTTP 429)
The model could not finish this step (HTTP 429): OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Provider diagnostic · member0 · work 01a238b8-8edd-74bc-84b1-7c2b9b3fbf79 · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

### Review · member1

- 95875b94-93de-4855-aaed-576aa82e75f6 · gap: Missing handling
  Proposed fix: Add a concrete control
- d01784dc-8849-4f1d-bf8c-2c908d1c644e · gap: Missing handling
  Proposed fix: Add a concrete control
- 328ad6e5-f71c-4ee4-96af-39177623fb52 · gap: Missing handling
  Proposed fix: Add a concrete control
- bf1c6d14-0df6-41f2-afac-d09f0fba1c87 · gap: Missing handling
  Proposed fix: Add a concrete control
- 25a4d096-3ea9-43e2-9f55-b08912d95984 · gap: Missing handling
  Proposed fix: Add a concrete control
- cc340090-2cb2-4750-90fa-7820910d9739 · gap: Missing handling
  Proposed fix: Add a concrete control
- bc4820e9-dd1d-433c-83dd-b8c86baf0583 · gap: Missing handling
  Proposed fix: Add a concrete control
- 8f39b708-f826-425e-ae6b-b411975f4b02 · gap: Missing handling
  Proposed fix: Add a concrete control
- 278aec4f-beca-4be2-906c-1a7d143fd965 · gap: Missing handling
  Proposed fix: Add a concrete control
### Review · member2

- 704772ca-1e59-4ca3-b66a-f96b98a77c95 · gap: Missing handling
  Proposed fix: Add a concrete control
- 418bc661-e9e9-4611-9401-5a0a9400a36b · gap: Missing handling
  Proposed fix: Add a concrete control
- e529a6ed-81e7-463c-8a0f-a282c5fe274f · gap: Missing handling
  Proposed fix: Add a concrete control
- a0480865-4963-4d1b-a822-a922799cfb8a · gap: Missing handling
  Proposed fix: Add a concrete control
- b0dffc23-9747-45be-a042-b19c80b186e7 · gap: Missing handling
  Proposed fix: Add a concrete control
- 73c5b5d2-cca2-4ecd-9b20-e47fd6c8b794 · gap: Missing handling
  Proposed fix: Add a concrete control
- d598f1fa-0591-48c8-8413-71346673a017 · gap: Missing handling
  Proposed fix: Add a concrete control
- 68221f20-ae26-40cf-981b-ceb770914559 · gap: Missing handling
  Proposed fix: Add a concrete control
- cf5cc96f-f200-479d-87c0-dfde7e1fe84b · gap: Missing handling
  Proposed fix: Add a concrete control
### Review · perplexity

- 8c2c11d3-6937-4ccf-ad3e-313bb2ed5c32 · gap: Missing handling
  Proposed fix: Add a concrete control
- 878bbed0-b3fd-4d91-9ac6-dd1a7cb41795 · gap: Missing handling
  Proposed fix: Add a concrete control
- d50229b6-feda-4eec-a032-8fe8f48ba082 · gap: Missing handling
  Proposed fix: Add a concrete control
- d4d59dda-9e4b-4082-b43f-0fc556744fe9 · gap: Missing handling
  Proposed fix: Add a concrete control
- 8e687b07-be59-4f27-8ee5-edf7ab87b155 · gap: Missing handling
  Proposed fix: Add a concrete control
- 10e0c886-eb5d-4281-b27e-dd9a175aa59f · gap: Missing handling
  Proposed fix: Add a concrete control
- ad2ebba7-ea3f-497a-a5a7-d3201134c70c · gap: Missing handling
  Proposed fix: Add a concrete control
- 3f943b3e-4025-4f1a-9c85-8375028d1437 · gap: Missing handling
  Proposed fix: Add a concrete control
- 05cdeeca-9be8-42f8-a596-86a011a257ae · gap: Missing handling
  Proposed fix: Add a concrete control
### Crosscheck auditing · version 9

### Crosscheck auditing · version 10

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-ae19-77b7-914b-224794e2fb3d · attempt 1

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Notice

each model has up to 3 min
Each attempt: up to 180 s total; first visible output within 180 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

## Provider diagnostic · fixture/member0 · work 01a238b8-ae19-77b7-914b-224794e2fb3d · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Call failure details · member0 · attempt 2

Code: PROVIDER_ERROR (HTTP 429)
The model could not finish this step (HTTP 429): OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

## Provider diagnostic · member0 · work 01a238b8-ae19-77b7-914b-224794e2fb3d · attempt 2

<!-- squad tournament answer -->
> OpenRouter HTTP 429: Synthetic offline HTTP 429; rate-limit retries exhausted: 3

### Audit · member2 · 0/5 closures sampled

Missing-case proposal: An additional scenario · Independent test · fix Add coverage

### Crosscheck ruling · version 11

### Crosscheck ruling · version 12

## Notice

each model has up to 5 min
Each attempt: up to 300 s total; first visible output within 300 s. Before any response: stop after 90 s of silence. After a response: stop after 30 s without provider activity.

### Ruling

- a1cd6a13-7eb5-4b3a-8164-d527b702ed12 · gap: Missing handling
  Proposed fix: Add a concrete control
- 8c2c11d3-6937-4ccf-ad3e-313bb2ed5c32 · gap: Missing handling
  Proposed fix: Add a concrete control
- 878bbed0-b3fd-4d91-9ac6-dd1a7cb41795 · gap: Missing handling
  Proposed fix: Add a concrete control
- 704772ca-1e59-4ca3-b66a-f96b98a77c95 · gap: Missing handling
  Proposed fix: Add a concrete control
- 6dba1780-8781-4b58-a4ae-28528f94bc34 · gap: Missing handling
  Proposed fix: Add a concrete control
- 418bc661-e9e9-4611-9401-5a0a9400a36b · gap: Missing handling
  Proposed fix: Add a concrete control
- a2b8f4ae-5651-4b5f-a743-9a62c0fdc4ac · gap: Missing handling
  Proposed fix: Add a concrete control
- d50229b6-feda-4eec-a032-8fe8f48ba082 · gap: Missing handling
  Proposed fix: Add a concrete control
- 09069a8a-aa9a-498a-9024-e47d783a908a · gap: Missing handling
  Proposed fix: Add a concrete control
- e529a6ed-81e7-463c-8a0f-a282c5fe274f · gap: Missing handling
  Proposed fix: Add a concrete control
- a0480865-4963-4d1b-a822-a922799cfb8a · gap: Missing handling
  Proposed fix: Add a concrete control
- b0dffc23-9747-45be-a042-b19c80b186e7 · gap: Missing handling
  Proposed fix: Add a concrete control
- d4d59dda-9e4b-4082-b43f-0fc556744fe9 · gap: Missing handling
  Proposed fix: Add a concrete control
- 42ebdb3f-de5e-48e0-806f-2173e6e8d571 · gap: Missing handling
  Proposed fix: Add a concrete control
- 8e687b07-be59-4f27-8ee5-edf7ab87b155 · gap: Missing handling
  Proposed fix: Add a concrete control
- 73c5b5d2-cca2-4ecd-9b20-e47fd6c8b794 · gap: Missing handling
  Proposed fix: Add a concrete control
- 96427ed8-7a30-4873-8bf4-75ba30451648 · gap: Missing handling
  Proposed fix: Add a concrete control
- d598f1fa-0591-48c8-8413-71346673a017 · gap: Missing handling
  Proposed fix: Add a concrete control
- 95875b94-93de-4855-aaed-576aa82e75f6 · gap: Missing handling
  Proposed fix: Add a concrete control
- d01784dc-8849-4f1d-bf8c-2c908d1c644e · gap: Missing handling
  Proposed fix: Add a concrete control
- 328ad6e5-f71c-4ee4-96af-39177623fb52 · gap: Missing handling
  Proposed fix: Add a concrete control
- bf1c6d14-0df6-41f2-afac-d09f0fba1c87 · gap: Missing handling
  Proposed fix: Add a concrete control
- 25a4d096-3ea9-43e2-9f55-b08912d95984 · gap: Missing handling
  Proposed fix: Add a concrete control
- cc340090-2cb2-4750-90fa-7820910d9739 · gap: Missing handling
  Proposed fix: Add a concrete control
- bc4820e9-dd1d-433c-83dd-b8c86baf0583 · gap: Missing handling
  Proposed fix: Add a concrete control
- 3537d18a-1ace-4470-84a1-ba1116415e7d · gap: Missing handling
  Proposed fix: Add a concrete control
- 8f39b708-f826-425e-ae6b-b411975f4b02 · gap: Missing handling
  Proposed fix: Add a concrete control
- 10e0c886-eb5d-4281-b27e-dd9a175aa59f · gap: Missing handling
  Proposed fix: Add a concrete control
- ad2ebba7-ea3f-497a-a5a7-d3201134c70c · gap: Missing handling
  Proposed fix: Add a concrete control
- 68221f20-ae26-40cf-981b-ceb770914559 · gap: Missing handling
  Proposed fix: Add a concrete control
- 212b9085-2483-4466-98d2-727d7a1ba4b9 · gap: Missing handling
  Proposed fix: Add a concrete control
- 3f943b3e-4025-4f1a-9c85-8375028d1437 · gap: Missing handling
  Proposed fix: Add a concrete control
- 05cdeeca-9be8-42f8-a596-86a011a257ae · gap: Missing handling
  Proposed fix: Add a concrete control
- 29b5d94b-6976-430a-9759-4753fd8e835a · gap: Missing handling
  Proposed fix: Add a concrete control
- 278aec4f-beca-4be2-906c-1a7d143fd965 · gap: Missing handling
  Proposed fix: Add a concrete control
- cf5cc96f-f200-479d-87c0-dfde7e1fe84b · gap: Missing handling
  Proposed fix: Add a concrete control
- Addition 01a238b8-ae19-77b7-914b-22454341b841 · kind: rejected: Already represented
### Crosscheck reporting · version 13

### Crosscheck reporting · version 14

### Coverage ledger

- a1cd6a13-7eb5-4b3a-8164-d527b702ed12 · "dependencies" case 0, "failure_states" case 0 · acceptance none
  Open: no accepted review.
- 8c2c11d3-6937-4ccf-ad3e-313bb2ed5c32 · "dependencies" case 0, "failure_states" case 1 · acceptance none
- 8c2c11d3-6937-4ccf-ad3e-313bb2ed5c32 · gap: Missing handling
  Proposed fix: Add a concrete control
- 878bbed0-b3fd-4d91-9ac6-dd1a7cb41795 · "dependencies" case 0, "failure_states" case 2 · acceptance none
- 878bbed0-b3fd-4d91-9ac6-dd1a7cb41795 · gap: Missing handling
  Proposed fix: Add a concrete control
- 704772ca-1e59-4ca3-b66a-f96b98a77c95 · "dependencies" case 0, "stakeholders" case 0 · acceptance none
- 704772ca-1e59-4ca3-b66a-f96b98a77c95 · gap: Missing handling
  Proposed fix: Add a concrete control
- 6dba1780-8781-4b58-a4ae-28528f94bc34 · "dependencies" case 0, "stakeholders" case 1 · acceptance none
  Open: no accepted review.
- 418bc661-e9e9-4611-9401-5a0a9400a36b · "dependencies" case 0, "stakeholders" case 2 · acceptance none
- 418bc661-e9e9-4611-9401-5a0a9400a36b · gap: Missing handling
  Proposed fix: Add a concrete control
- a2b8f4ae-5651-4b5f-a743-9a62c0fdc4ac · "dependencies" case 1, "failure_states" case 0 · acceptance none
  Open: no accepted review.
- d50229b6-feda-4eec-a032-8fe8f48ba082 · "dependencies" case 1, "failure_states" case 1 · acceptance none
- d50229b6-feda-4eec-a032-8fe8f48ba082 · gap: Missing handling
  Proposed fix: Add a concrete control
- 09069a8a-aa9a-498a-9024-e47d783a908a · "dependencies" case 1, "failure_states" case 2 · acceptance none
  Open: no accepted review.
- e529a6ed-81e7-463c-8a0f-a282c5fe274f · "dependencies" case 1, "stakeholders" case 0 · acceptance none
- e529a6ed-81e7-463c-8a0f-a282c5fe274f · gap: Missing handling
  Proposed fix: Add a concrete control
- a0480865-4963-4d1b-a822-a922799cfb8a · "dependencies" case 1, "stakeholders" case 1 · acceptance none
- a0480865-4963-4d1b-a822-a922799cfb8a · gap: Missing handling
  Proposed fix: Add a concrete control
- b0dffc23-9747-45be-a042-b19c80b186e7 · "dependencies" case 1, "stakeholders" case 2 · acceptance none
- b0dffc23-9747-45be-a042-b19c80b186e7 · gap: Missing handling
  Proposed fix: Add a concrete control
- d4d59dda-9e4b-4082-b43f-0fc556744fe9 · "dependencies" case 2, "failure_states" case 0 · acceptance none
- d4d59dda-9e4b-4082-b43f-0fc556744fe9 · gap: Missing handling
  Proposed fix: Add a concrete control
- 42ebdb3f-de5e-48e0-806f-2173e6e8d571 · "dependencies" case 2, "failure_states" case 1 · acceptance none
  Open: no accepted review.
- 8e687b07-be59-4f27-8ee5-edf7ab87b155 · "dependencies" case 2, "failure_states" case 2 · acceptance none
- 8e687b07-be59-4f27-8ee5-edf7ab87b155 · gap: Missing handling
  Proposed fix: Add a concrete control
- 73c5b5d2-cca2-4ecd-9b20-e47fd6c8b794 · "dependencies" case 2, "stakeholders" case 0 · acceptance none
- 73c5b5d2-cca2-4ecd-9b20-e47fd6c8b794 · gap: Missing handling
  Proposed fix: Add a concrete control
- 96427ed8-7a30-4873-8bf4-75ba30451648 · "dependencies" case 2, "stakeholders" case 1 · acceptance none
  Open: no accepted review.
- d598f1fa-0591-48c8-8413-71346673a017 · "dependencies" case 2, "stakeholders" case 2 · acceptance none
- d598f1fa-0591-48c8-8413-71346673a017 · gap: Missing handling
  Proposed fix: Add a concrete control
- 95875b94-93de-4855-aaed-576aa82e75f6 · "failure_states" case 0, "stakeholders" case 0 · acceptance none
- 95875b94-93de-4855-aaed-576aa82e75f6 · gap: Missing handling
  Proposed fix: Add a concrete control
- d01784dc-8849-4f1d-bf8c-2c908d1c644e · "failure_states" case 0, "stakeholders" case 1 · acceptance none
- d01784dc-8849-4f1d-bf8c-2c908d1c644e · gap: Missing handling
  Proposed fix: Add a concrete control
- 328ad6e5-f71c-4ee4-96af-39177623fb52 · "failure_states" case 0, "stakeholders" case 2 · acceptance none
- 328ad6e5-f71c-4ee4-96af-39177623fb52 · gap: Missing handling
  Proposed fix: Add a concrete control
- bf1c6d14-0df6-41f2-afac-d09f0fba1c87 · "failure_states" case 1, "stakeholders" case 0 · acceptance none
- bf1c6d14-0df6-41f2-afac-d09f0fba1c87 · gap: Missing handling
  Proposed fix: Add a concrete control
- 25a4d096-3ea9-43e2-9f55-b08912d95984 · "failure_states" case 1, "stakeholders" case 1 · acceptance none
- 25a4d096-3ea9-43e2-9f55-b08912d95984 · gap: Missing handling
  Proposed fix: Add a concrete control
- cc340090-2cb2-4750-90fa-7820910d9739 · "failure_states" case 1, "stakeholders" case 2 · acceptance none
- cc340090-2cb2-4750-90fa-7820910d9739 · gap: Missing handling
  Proposed fix: Add a concrete control
- bc4820e9-dd1d-433c-83dd-b8c86baf0583 · "failure_states" case 2, "stakeholders" case 0 · acceptance none
- bc4820e9-dd1d-433c-83dd-b8c86baf0583 · gap: Missing handling
  Proposed fix: Add a concrete control
- 3537d18a-1ace-4470-84a1-ba1116415e7d · "failure_states" case 2, "stakeholders" case 1 · acceptance none
  Open: no accepted review.
- 8f39b708-f826-425e-ae6b-b411975f4b02 · "failure_states" case 2, "stakeholders" case 2 · acceptance none
- 8f39b708-f826-425e-ae6b-b411975f4b02 · gap: Missing handling
  Proposed fix: Add a concrete control
- 10e0c886-eb5d-4281-b27e-dd9a175aa59f · "dependencies" case 0 · acceptance none
- 10e0c886-eb5d-4281-b27e-dd9a175aa59f · gap: Missing handling
  Proposed fix: Add a concrete control
- ad2ebba7-ea3f-497a-a5a7-d3201134c70c · "dependencies" case 1 · acceptance none
- ad2ebba7-ea3f-497a-a5a7-d3201134c70c · gap: Missing handling
  Proposed fix: Add a concrete control
- 68221f20-ae26-40cf-981b-ceb770914559 · "dependencies" case 2 · acceptance none
- 68221f20-ae26-40cf-981b-ceb770914559 · gap: Missing handling
  Proposed fix: Add a concrete control
- 212b9085-2483-4466-98d2-727d7a1ba4b9 · "failure_states" case 0 · acceptance none
  Open: no accepted review.
- 3f943b3e-4025-4f1a-9c85-8375028d1437 · "failure_states" case 1 · acceptance none
- 3f943b3e-4025-4f1a-9c85-8375028d1437 · gap: Missing handling
  Proposed fix: Add a concrete control
- 05cdeeca-9be8-42f8-a596-86a011a257ae · "failure_states" case 2 · acceptance none
- 05cdeeca-9be8-42f8-a596-86a011a257ae · gap: Missing handling
  Proposed fix: Add a concrete control
- 29b5d94b-6976-430a-9759-4753fd8e835a · "stakeholders" case 0 · acceptance none
  Open: no accepted review.
- 278aec4f-beca-4be2-906c-1a7d143fd965 · "stakeholders" case 1 · acceptance none
- 278aec4f-beca-4be2-906c-1a7d143fd965 · gap: Missing handling
  Proposed fix: Add a concrete control
- cf5cc96f-f200-479d-87c0-dfde7e1fe84b · "stakeholders" case 2 · acceptance none
- cf5cc96f-f200-479d-87c0-dfde7e1fe84b · gap: Missing handling
  Proposed fix: Add a concrete control
Missing inventories: member0


Failed reviewers: member0

Failed auditors: member0

Cap omissions: 0

Clean audit: false

Bounded stop: false. COMPLETE means script execution finished. This is not proof of completeness.

### Crosscheck complete · version 15

