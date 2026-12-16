//! grafico.svg determinístico: boias da demo por tipo de evento.
use crate::exemplo::eventos_demo;
use std::collections::BTreeMap;

pub fn grafico_svg() -> String {
    let mut por_tipo: BTreeMap<String, usize> = BTreeMap::new();
    for (tipo, _) in eventos_demo() {
        *por_tipo.entry(tipo).or_default() += 1;
    }
    let max = *por_tipo.values().max().unwrap_or(&1) as f64;
    let mut barras = String::new();
    for (i, (tipo, n)) in por_tipo.iter().enumerate() {
        let y = 84 + i * 44;
        let w = (*n as f64 / max * 430.0).round() as i64;
        barras.push_str(&format!(
            "<text x=\"24\" y=\"{}\" font-family=\"monospace\" font-size=\"14\" fill=\"#173f35\">{}</text>\
             <rect x=\"230\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"13\" fill=\"#1b7f79\"/>\
             <circle cx=\"{}\" cy=\"{}\" r=\"9\" fill=\"#e4572e\" stroke=\"#fff7e8\" stroke-width=\"3\"/>\
             <text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#173f35\">{}</text>\n",
            y + 18,
            tipo,
            y,
            w,
            230 + w,
            y + 13,
            248 + w,
            y + 18,
            n
        ));
    }
    let altura = 110 + por_tipo.len() * 44;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"{altura}\" viewBox=\"0 0 820 {altura}\">\n\
         <rect width=\"820\" height=\"{altura}\" fill=\"#eef7f2\"/>\n\
         <text x=\"24\" y=\"40\" font-family=\"Georgia,serif\" font-size=\"26\" fill=\"#173f35\">ARA 787 · SSE &amp; Streams — boias por tipo (demo)</text>\n\
         <text x=\"24\" y=\"64\" font-family=\"monospace\" font-size=\"13\" fill=\"#4c6b5d\">12 eventos · cliente cai no id 5 · replay 6–12 sem duplicar</text>\n\
         {barras}</svg>\n"
    )
}
