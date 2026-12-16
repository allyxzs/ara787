//! Núcleo SSE: eventos, fio text/event-stream, buffer circular de replay,
//! reconexão por Last-Event-ID, heartbeat e retry com backoff.

#[derive(Debug, Clone, PartialEq)]
pub struct Evento {
    pub id: u64,
    pub tipo: String,
    pub dados: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Replay {
    pub eventos: Vec<Evento>,
    /// true quando o cliente ficou para trás além do buffer (eventos perdidos).
    pub lacuna: bool,
    pub perdidos: u64,
    pub proximo_id: u64,
}

/// Formata um evento no fio SSE. Dados multilinha viram várias linhas `data:`.
pub fn formatar_evento(e: &Evento, retry_ms: Option<u64>) -> String {
    let mut s = String::new();
    if let Some(r) = retry_ms {
        s.push_str(&format!("retry: {r}\n"));
    }
    s.push_str(&format!("id: {}\n", e.id));
    if !e.tipo.is_empty() && e.tipo != "message" {
        s.push_str(&format!("event: {}\n", e.tipo));
    }
    for linha in e.dados.split('\n') {
        s.push_str(&format!("data: {linha}\n"));
    }
    s.push('\n');
    s
}

/// Heartbeat SSE: comentário (linha começando com `:`), ignorado pelo cliente
/// mas mantém a conexão viva através de proxies.
pub fn heartbeat() -> &'static str {
    ": heartbeat\n\n"
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct FluxoLido {
    pub eventos: Vec<Evento>,
    pub heartbeats: usize,
    pub retry_ms: Option<u64>,
}

/// Lê um trecho de text/event-stream (como o EventSource faria).
pub fn ler_fluxo(texto: &str) -> FluxoLido {
    let mut out = FluxoLido::default();
    let (mut id, mut tipo, mut dados) = (0u64, String::new(), Vec::<String>::new());
    let mut tem = false;
    for linha in texto.lines() {
        if linha.is_empty() {
            if tem {
                out.eventos.push(Evento {
                    id,
                    tipo: if tipo.is_empty() { "message".into() } else { tipo.clone() },
                    dados: dados.join("\n"),
                });
            }
            tipo.clear();
            dados.clear();
            tem = false;
            continue;
        }
        if let Some(comentario) = linha.strip_prefix(':') {
            if comentario.trim() == "heartbeat" {
                out.heartbeats += 1;
            }
            continue;
        }
        let (campo, valor) = match linha.split_once(':') {
            Some((c, v)) => (c, v.strip_prefix(' ').unwrap_or(v)),
            None => (linha, ""),
        };
        match campo {
            "id" => {
                id = valor.parse().unwrap_or(id);
                tem = true;
            }
            "event" => {
                tipo = valor.to_string();
                tem = true;
            }
            "data" => {
                dados.push(valor.to_string());
                tem = true;
            }
            "retry" => out.retry_ms = valor.parse().ok(),
            _ => {}
        }
    }
    out
}

/// Hub com buffer circular: guarda os últimos `capacidade` eventos para
/// replay quando um cliente reconecta com Last-Event-ID.
#[derive(Debug, Clone)]
pub struct Hub {
    pub capacidade: usize,
    buffer: Vec<Evento>,
    proximo: u64,
}

impl Hub {
    pub fn new(capacidade: usize) -> Self {
        Hub { capacidade: capacidade.max(1), buffer: Vec::new(), proximo: 1 }
    }
    pub fn publicar(&mut self, tipo: &str, dados: &str) -> Evento {
        let e = Evento { id: self.proximo, tipo: tipo.into(), dados: dados.into() };
        self.proximo += 1;
        self.buffer.push(e.clone());
        if self.buffer.len() > self.capacidade {
            self.buffer.remove(0);
        }
        e
    }
    pub fn ultimo_id(&self) -> u64 {
        self.proximo - 1
    }
    pub fn mais_antigo(&self) -> Option<u64> {
        self.buffer.first().map(|e| e.id)
    }
    /// O que enviar a quem reconecta dizendo "vi até `ultimo_visto`".
    /// Sem duplicar o já visto; se o buffer já descartou o seguinte, há lacuna.
    pub fn replay_desde(&self, ultimo_visto: u64) -> Replay {
        let eventos: Vec<Evento> =
            self.buffer.iter().filter(|e| e.id > ultimo_visto).cloned().collect();
        let (lacuna, perdidos) = match self.mais_antigo() {
            Some(antigo) if ultimo_visto + 1 < antigo => {
                (true, antigo - ultimo_visto - 1)
            }
            _ => (false, 0),
        };
        Replay { eventos, lacuna, perdidos, proximo_id: self.proximo }
    }
}

/// Backoff de reconexão: retry base dobrando até o teto (ms).
pub fn backoff_ms(tentativa: u32, base_ms: u64, teto_ms: u64) -> u64 {
    let mut v = base_ms;
    for _ in 0..tentativa {
        v = v.saturating_mul(2).min(teto_ms);
    }
    v.min(teto_ms)
}

/// Heartbeat vencido? (sem evento nem comentário há mais que o intervalo)
pub fn heartbeat_vencido(segundos_sem_sinal: u64, intervalo_s: u64) -> bool {
    segundos_sem_sinal >= intervalo_s
}

#[derive(Debug, Clone, PartialEq)]
pub struct Simulacao {
    pub total_publicados: u64,
    pub capacidade: usize,
    pub ultimo_visto: u64,
    pub replay: Replay,
    pub fio: String,
    pub veredito: String,
}

/// Simula: publica `eventos` num hub de `capacidade`, cliente que viu até
/// `ultimo_visto` reconecta e recebe o replay (com retry + heartbeat).
pub fn simular(eventos: &[(String, String)], capacidade: usize, ultimo_visto: u64) -> Simulacao {
    let mut hub = Hub::new(capacidade);
    for (tipo, dados) in eventos {
        hub.publicar(tipo, dados);
    }
    let replay = hub.replay_desde(ultimo_visto);
    let mut fio = String::from(heartbeat());
    for (i, e) in replay.eventos.iter().enumerate() {
        fio.push_str(&formatar_evento(e, if i == 0 { Some(3000) } else { None }));
    }
    let veredito = if replay.lacuna {
        format!(
            "lacuna: {} evento(s) saíram do buffer antes da reconexão — aumente a capacidade ou faça snapshot",
            replay.perdidos
        )
    } else if replay.eventos.is_empty() {
        "cliente em dia: nada a reenviar, só heartbeat".into()
    } else {
        format!(
            "reconexão limpa: {} evento(s) reenviados sem duplicar o id {}",
            replay.eventos.len(),
            ultimo_visto
        )
    };
    Simulacao {
        total_publicados: hub.ultimo_id(),
        capacidade,
        ultimo_visto,
        replay,
        fio,
        veredito,
    }
}

pub fn relatorio_texto(s: &Simulacao) -> String {
    let mut t = format!(
        "publicados: {} · buffer: {} · cliente viu até: {}\nveredito: {}\n\n--- fio SSE do replay ---\n{}",
        s.total_publicados, s.capacidade, s.ultimo_visto, s.veredito, s.fio
    );
    if s.replay.eventos.is_empty() {
        t.push_str("(nenhum evento no replay)\n");
    }
    t
}
