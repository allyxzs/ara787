use crate::nucleo::{simular, Simulacao};

/// Demo determinística (referência fixa 2026-12-16): canal de pedidos,
/// cliente cai após o id 5 e reconecta com Last-Event-ID: 5.
pub fn eventos_demo() -> Vec<(String, String)> {
    [
        ("pedido.criado", "{\"pedido\":101,\"total\":59.90}"),
        ("pedido.pago", "{\"pedido\":101}"),
        ("pedido.criado", "{\"pedido\":102,\"total\":129.00}"),
        ("estoque.baixo", "{\"sku\":\"caneca-azul\",\"restam\":3}"),
        ("pedido.enviado", "{\"pedido\":101,\"rastreio\":\"BR123\"}"),
        ("pedido.criado", "{\"pedido\":103,\"total\":19.90}"),
        ("pedido.pago", "{\"pedido\":102}"),
        ("pedido.cancelado", "{\"pedido\":103,\"motivo\":\"cliente\"}"),
        ("estoque.baixo", "{\"sku\":\"caderno-a5\",\"restam\":1}"),
        ("pedido.enviado", "{\"pedido\":102,\"rastreio\":\"BR456\"}"),
        ("pedido.entregue", "{\"pedido\":101}"),
        ("resumo.dia", "{\"pedidos\":3,\"receita\":208.80}"),
    ]
    .iter()
    .map(|(t, d)| (t.to_string(), d.to_string()))
    .collect()
}

pub fn simulacao_demo() -> Simulacao {
    simular(&eventos_demo(), 8, 5)
}
