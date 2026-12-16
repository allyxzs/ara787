use ara787::exemplo::simulacao_demo;
use ara787::grafico::grafico_svg;
use ara787::json::ler_pedido;
use ara787::nucleo::*;
use ara787::web::rotear;

#[test]
fn formata_evento_multilinha() {
    let e = Evento { id: 7, tipo: "pedido.criado".into(), dados: "linha1\nlinha2".into() };
    let fio = formatar_evento(&e, Some(3000));
    assert_eq!(fio, "retry: 3000\nid: 7\nevent: pedido.criado\ndata: linha1\ndata: linha2\n\n");
}

#[test]
fn tipo_message_omite_event() {
    let e = Evento { id: 1, tipo: "message".into(), dados: "oi".into() };
    assert!(!formatar_evento(&e, None).contains("event:"));
}

#[test]
fn le_fluxo_com_heartbeat_e_retry() {
    let fio = ": heartbeat\n\nretry: 5000\nid: 3\nevent: ping\ndata: a\ndata: b\n\n";
    let lido = ler_fluxo(fio);
    assert_eq!(lido.heartbeats, 1);
    assert_eq!(lido.retry_ms, Some(5000));
    assert_eq!(lido.eventos.len(), 1);
    assert_eq!(lido.eventos[0].dados, "a\nb");
    assert_eq!(lido.eventos[0].id, 3);
}

#[test]
fn replay_nao_duplica_o_ja_visto() {
    let mut hub = Hub::new(10);
    for i in 1..=6 {
        hub.publicar("t", &i.to_string());
    }
    let r = hub.replay_desde(4);
    assert_eq!(r.eventos.iter().map(|e| e.id).collect::<Vec<_>>(), vec![5, 6]);
    assert!(!r.lacuna);
}

#[test]
fn lacuna_quando_buffer_descarta() {
    let mut hub = Hub::new(3);
    for i in 1..=10 {
        hub.publicar("t", &i.to_string());
    }
    let r = hub.replay_desde(2);
    assert!(r.lacuna);
    assert_eq!(r.perdidos, 5); // ids 3..7 fora do buffer (restam 8,9,10)
    assert_eq!(r.eventos.first().unwrap().id, 8);
}

#[test]
fn cliente_em_dia_recebe_vazio() {
    let s = simular(&[("a".into(), "1".into())], 8, 1);
    assert!(s.replay.eventos.is_empty());
    assert!(s.veredito.contains("em dia"));
}

#[test]
fn backoff_dobra_ate_o_teto() {
    assert_eq!(backoff_ms(0, 1000, 30000), 1000);
    assert_eq!(backoff_ms(2, 1000, 30000), 4000);
    assert_eq!(backoff_ms(10, 1000, 30000), 30000);
    assert!(heartbeat_vencido(15, 15));
    assert!(!heartbeat_vencido(14, 15));
}

#[test]
fn demo_deterministica() {
    let a = simulacao_demo();
    let b = simulacao_demo();
    assert_eq!(a, b);
    assert_eq!(a.total_publicados, 12);
    assert_eq!(a.replay.eventos.len(), 7); // ids 6..12
    assert_eq!(a.replay.eventos[0].id, 6);
    assert!(!a.replay.lacuna);
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("pedido.criado"));
}

#[test]
fn ler_pedido_json() {
    let (evs, cap, ultimo) = ler_pedido(
        r#"{"eventos":[{"tipo":"a","dados":"{\"x\":1}"},{"tipo":"b","dados":"oi"}],"capacidade":4,"ultimo_id":1}"#,
    );
    assert_eq!(evs.len(), 2);
    assert_eq!(evs[0].1, "{\"x\":1}");
    assert_eq!(cap, 4);
    assert_eq!(ultimo, 1);
}

#[test]
fn rotas_health_demo_post_pagina_stream() {
    let (st, _, corpo) = rotear("GET", "/api/health", "");
    assert_eq!(st, 200);
    assert!(corpo.contains("\"ok\":true") && corpo.contains("\"porta\":7870"));
    let (st, _, corpo) = rotear("GET", "/api/demo", "");
    assert_eq!(st, 200);
    assert!(corpo.contains("\"total_publicados\":12"));
    let (st, tipo, corpo) = rotear("GET", "/api/stream", "");
    assert_eq!(st, 200);
    assert!(tipo.starts_with("text/event-stream"));
    assert!(corpo.contains("id: 12") && corpo.contains(": heartbeat"));
    let (st, _, corpo) = rotear(
        "POST",
        "/api/simular",
        r#"{"eventos":[{"tipo":"a","dados":"1"},{"tipo":"b","dados":"2"}],"capacidade":8,"ultimo_id":1}"#,
    );
    assert_eq!(st, 200);
    assert!(corpo.contains("\"id\":2"));
    let (st, _, _) = rotear("POST", "/api/simular", "{}");
    assert_eq!(st, 400);
    let (st, _, pagina) = rotear("GET", "/", "");
    assert_eq!(st, 200);
    assert!(pagina.contains("cachoeira") || pagina.contains("comporta"));
    assert_eq!(rotear("GET", "/nada", "").0, 404);
    assert_eq!(rotear("DELETE", "/api/demo", "").0, 405);
}
