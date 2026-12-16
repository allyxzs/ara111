//! SVG determinístico gerado pelo próprio código: exercícios por nível.

use crate::nucleo::exercicios;

pub fn grafico_svg() -> String {
    let lista = exercicios();
    let contagens: Vec<(u8, usize)> = (1..=3)
        .map(|nivel| (nivel, lista.iter().filter(|e| e.nivel == nivel).count()))
        .collect();
    let maximo = contagens.iter().map(|(_, c)| *c).max().unwrap_or(1);
    let (largura, altura, base, topo) = (880, 460, 390, 100);
    let cores = ["#38bdf8", "#2563eb", "#facc15"];
    let mut s = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{largura}\" height=\"{altura}\" \
         viewBox=\"0 0 {largura} {altura}\">\n\
         <rect width=\"{largura}\" height=\"{altura}\" rx=\"24\" fill=\"#0a1633\"/>\n\
         <text x=\"48\" y=\"52\" font-family=\"sans-serif\" font-size=\"26\" font-weight=\"bold\" \
         fill=\"#eff6ff\">Python Essencial — exercícios por nível</text>\n\
         <text x=\"48\" y=\"80\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#bfdbfe\">\
         {} exercícios de completar lacunas · primeiros programas guiados</text>\n\
         <line x1=\"56\" y1=\"{base}\" x2=\"{}\" y2=\"{base}\" stroke=\"#38bdf8\" stroke-width=\"2\"/>\n",
        lista.len(),
        largura - 40
    );
    for (i, (nivel, conta)) in contagens.iter().enumerate() {
        let h = (base - topo) * conta / maximo;
        let x = 170 + i * 230;
        s.push_str(&format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"130\" height=\"{h}\" rx=\"16\" fill=\"{}\"/>\n\
             <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"30\" font-weight=\"bold\" \
             fill=\"#eff6ff\">{conta}</text>\n\
             <text x=\"{}\" y=\"{}\" text-anchor=\"middle\" font-size=\"15\" fill=\"#bfdbfe\">nível {nivel}</text>\n",
            base - h,
            cores[i],
            x + 65,
            base - h - 14,
            x + 65,
            base + 28
        ));
    }
    s.push_str("</svg>\n");
    s
}
