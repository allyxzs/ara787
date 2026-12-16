# ARA 787 · SSE & Streams

![demo](assets/demo.gif)

![logo](assets/logo.svg)

**Boias de eventos descendo o rio: se o cliente cai da margem, volta dizendo o último id que viu — e só recebe as boias que faltam.**

Ferramenta local e privada (Rust, só stdlib, zero crates) para desenhar e testar fluxos **Server-Sent Events** (`text/event-stream`): formatação do fio, parsing como o `EventSource` faz, buffer circular de replay, reconexão por `Last-Event-ID`, heartbeat e `retry` com backoff. Nada sai da sua máquina: o servidor escuta só em `127.0.0.1:7870`, sem rede externa, sem CDN, sem telemetria.

## O que faz

- **Formata o fio SSE** — `id:`, `event:`, `data:` multilinha (uma linha `data:` por linha), `retry:` e heartbeat como comentário (`: heartbeat`).
- **Lê um fluxo** de volta (eventos, heartbeats contados, retry anunciado).
- **Hub com buffer circular** — guarda os últimos N eventos; na reconexão, reenvia só os ids maiores que o `Last-Event-ID`, sem duplicar.
- **Detecta lacuna** — se o cliente ficou para trás além do buffer, diz quantos eventos se perderam e sugere aumentar o buffer ou fazer snapshot.
- **Backoff de reconexão** dobrando até o teto e checagem de heartbeat vencido.
- **Endpoint SSE de verdade** — `GET /api/stream` devolve `text/event-stream` e honra o cabeçalho `Last-Event-ID`.

## Exemplo conferido (demo)

`./bin/ara787 demo` — canal de pedidos, cliente cai após o id 5 e reconecta:

```text
ARA 787 · SSE & Streams — demonstração (2026-12-16)
publicados: 12 · buffer: 8 · cliente viu até: 5
veredito: reconexão limpa: 7 evento(s) reenviados sem duplicar o id 5

--- fio SSE do replay ---
: heartbeat

retry: 3000
id: 6
event: pedido.criado
data: {"pedido":103,"total":19.90}

id: 7
event: pedido.pago
data: {"pedido":102}
...
id: 12
event: resumo.dia
data: {"pedidos":3,"receita":208.80}
```

![print da interface](assets/print.png)

![gráfico](assets/grafico.svg)

## Como rodar

Pré-requisitos: Rust (cargo) — nenhuma crate externa é baixada.

```sh
./bin/ara787 demo                          # replay determinístico da demonstração
./bin/ara787 simular exemplo/eventos.json  # simula reconexão a partir de um JSON
./bin/ara787 simular exemplo/eventos.json --json
./bin/ara787 grafico                       # regenera assets/grafico.svg
./bin/ara787 serve                         # rio interativo em http://127.0.0.1:7870/
./bin/ara787 --version
```

O JSON de entrada: `{"eventos":[{"tipo":"pedido.criado","dados":"{...}"}], "capacidade":8, "ultimo_id":5}`. `simular` sai com código 1 se houver lacuna (útil em CI local). Com `make`: `make test`, `make demo`, `make check`, `make serve`.

## API local

| Rota | O que faz |
| --- | --- |
| `GET /` | rio com cachoeira, comporta e boias do replay |
| `GET /api/health` | `{"ok":true,"agente":"ara787","porta":7870}` |
| `GET /api/demo` | simulação da demonstração em JSON |
| `GET /api/stream` | fluxo `text/event-stream` (honra `Last-Event-ID`) |
| `POST /api/simular` | `{"eventos":[...],"capacidade":8,"ultimo_id":5}` → replay + fio |

## Testes

```sh
cargo test        # ou make check (testes + gráfico byte a byte + demo)
```

11 testes de integração: formatação multilinha, parsing com heartbeat/retry, replay sem duplicar, lacuna de buffer, cliente em dia, backoff, demo e gráfico determinísticos e as rotas HTTP (health/demo/POST/página/stream).

## Privacidade

100% local e offline: sem contas, sem rede externa, sem telemetria. Seus eventos nunca saem da máquina.

## Licença

MIT © 2026 allyxzs — veja [LICENSE](LICENSE).
