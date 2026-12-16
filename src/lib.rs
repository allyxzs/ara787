//! ARA 787 · SSE & Streams — fluxos de eventos do servidor, 100% local.
//! Formatação/parsing SSE (text/event-stream), buffer de replay com
//! Last-Event-ID, heartbeat e reconexão. Só stdlib, servidor em 127.0.0.1:7870.
pub mod exemplo;
pub mod grafico;
pub mod json;
pub mod nucleo;
pub mod web;
