//! UI do ARA 111: escuro azul-marinho, vidro, acentos azul/amarelo,
//! trilha de exercícios em pílulas e lacuna para completar e conferir.

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 111 · Python Essencial</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;color:#eff6ff;min-height:100vh;
background:radial-gradient(860px 480px at 88% -10%,#2563eb55,transparent),
radial-gradient(640px 400px at -10% 40%,#facc1526,transparent),#060f26}
header{max-width:1080px;margin:0 auto;padding:34px 22px 4px}
h1{margin:0;font-size:clamp(34px,5vw,56px);letter-spacing:-1px}
h1 .py{background:linear-gradient(90deg,#38bdf8,#facc15);-webkit-background-clip:text;
background-clip:text;color:transparent}
.sub{color:#bfdbfe;max-width:640px;line-height:1.55}
nav{display:flex;gap:8px;flex-wrap:wrap;margin:18px 0}
nav a{color:#dbeafe;text-decoration:none;padding:8px 16px;border-radius:999px;
background:#ffffff12;border:1px solid #ffffff2b}
nav a:hover{border-color:#facc15}
main{max-width:1080px;margin:0 auto;padding:8px 22px 44px;display:grid;gap:18px}
.pilula{display:inline-block;padding:4px 12px;border-radius:999px;background:#2563eb33;
color:#bfdbfe;font-size:12px}
.trilha{display:flex;gap:8px;flex-wrap:wrap}
.trilha button{width:46px;height:46px;border-radius:999px;border:1px solid #ffffff33;
background:#ffffff10;color:#dbeafe;font:inherit;font-weight:700;cursor:pointer}
.trilha button.atual{background:#facc15;color:#111;border-color:#facc15}
.trilha button.certa{background:#2563eb;color:#fff;border-color:#38bdf8}
.trilha button.errada{background:#7f1d1d;color:#fecaca}
.palco{display:grid;grid-template-columns:1.25fr .75fr;gap:18px}
@media(max-width:860px){.palco{grid-template-columns:1fr}}
.painel{border-radius:26px;padding:26px;background:#ffffff0d;border:1px solid #ffffff22;
backdrop-filter:blur(12px)}
pre{background:#030a1d;border:1px solid #2563eb66;border-radius:18px;padding:20px;
font-size:17px;line-height:1.7;color:#bae6fd;overflow:auto}
pre .lacuna{color:#facc15;font-weight:800}
label{display:block;margin:16px 0 6px;color:#bfdbfe;font-size:14px}
input{width:100%;padding:13px 16px;border-radius:14px;border:1px solid #ffffff33;
background:#0a1633;color:#eff6ff;font:inherit;font-family:ui-monospace,monospace;font-size:17px}
button.acao{margin-top:18px;background:#facc15;color:#111;border:0;border-radius:999px;
padding:13px 28px;font:inherit;font-weight:800;cursor:pointer}
button.acao:hover{background:#fde047}
button.ghost{background:transparent;color:#bfdbfe;border:1px solid #ffffff33;margin-left:10px}
#retorno{margin-top:16px;line-height:1.6;min-height:52px}
.placar b{display:block;font-size:64px;line-height:1;color:#facc15}
.placar span{font-size:12px;color:#93c5fd;text-transform:uppercase;letter-spacing:1px}
.barra{height:14px;border-radius:999px;background:#ffffff18;overflow:hidden;margin:18px 0}
.barra i{display:block;height:100%;width:0;background:linear-gradient(90deg,#38bdf8,#facc15);
transition:width .4s ease}
footer{color:#93c5fd;font-size:13px;text-align:center;padding:0 20px 30px}
</style></head><body>
<header>
<span class="pilula">ARA 111 · Fundamentos &amp; Aprendizado · 127.0.0.1:1110</span>
<h1>Python <span class="py">Essencial</span></h1>
<p class="sub">Primeiros programas em Python com exercícios guiados.
Complete a lacuna de cada código, confira na hora e avance pela trilha
de pílulas — tudo local, sem conta e sem pressa.</p>
<nav><a href="#trilha">Trilha</a><a href="#exercicio">Exercício</a><a href="/api/demo">API demo</a></nav>
</header>
<main>
<section id="trilha"><h2>Trilha de exercícios</h2><div class="trilha" id="pilulas"></div></section>
<section class="palco" id="exercicio">
<div class="painel">
<span class="pilula" id="meta">…</span>
<h2 id="titulo" style="margin:12px 0 6px">Carregando…</h2>
<p id="enunciado" style="color:#bfdbfe"></p>
<pre id="codigo"></pre>
<label for="resposta">Complete a lacuna <code>___</code> com:</label>
<input id="resposta" autocomplete="off" spellcheck="false" placeholder="sua resposta">
<button class="acao" id="conferir">Conferir</button>
<button class="acao ghost" id="dica">Dica</button>
<button class="acao ghost" id="proximo">Próximo →</button>
<p id="retorno"></p>
</div>
<aside class="painel placar">
<div><b id="acertos">0/12</b><span>acertos na trilha</span></div>
<div class="barra"><i id="progresso"></i></div>
<p id="medalha" style="color:#bfdbfe;line-height:1.6">Responda o primeiro
exercício para começar a contagem. Errar faz parte: a explicação vem junto.</p>
</aside>
</section>
</main>
<footer>Local e privado: 127.0.0.1:1110, zero crates externas, nada sai da máquina.</footer>
<script>
const $=id=>document.getElementById(id);
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
let exercicios=[],atual=0,respostas={},estados={};
function mostrar(){
 const ex=exercicios[atual];
 $('meta').textContent=ex.id+' · nível '+ex.nivel+' · '+ex.topico;
 $('titulo').textContent=ex.titulo;
 $('enunciado').textContent=ex.enunciado;
 $('codigo').innerHTML=esc(ex.codigo).replace('___','<span class="lacuna">___</span>');
 $('resposta').value=respostas[ex.id]||'';
 $('retorno').textContent='';
 document.querySelectorAll('#pilulas button').forEach((b,i)=>{
  b.className=(i===atual?'atual ':'')+(estados[exercicios[i].id]||'');});
 $('resposta').focus();
}
async function conferir(){
 const ex=exercicios[atual];
 respostas[ex.id]=$('resposta').value;
 const r=await fetch('/api/corrigir',{method:'POST',headers:{'content-type':'application/json'},
  body:JSON.stringify({respostas})});
 const d=await r.json();
 if(!d.ok){$('retorno').textContent='⚠️ '+d.erro;return;}
 const det=d.resultado.detalhes.find(x=>x.id===ex.id);
 estados[ex.id]=det.correta?'certa':'errada';
 $('retorno').innerHTML=(det.correta?'✅ <b>Isso!</b> ':'❌ <b>Quase.</b> A lacuna era <code>'+
  esc(det.certa)+'</code>. ')+esc(det.explicacao);
 const respondidas=Object.keys(respostas).filter(k=>respostas[k].trim()).length;
 $('acertos').textContent=d.resultado.acertos+'/'+d.resultado.total;
 $('progresso').style.width=(respondidas/d.resultado.total*100)+'%';
 $('medalha').textContent=d.resultado.medalha+(d.resultado.proximo?
  ' Próximo sugerido: '+d.resultado.proximo+'.':'');
 mostrarPilulas();
}
function mostrarPilulas(){
 document.querySelectorAll('#pilulas button').forEach((b,i)=>{
  b.className=(i===atual?'atual ':'')+(estados[exercicios[i].id]||'');});
}
$('conferir').addEventListener('click',conferir);
$('resposta').addEventListener('keydown',e=>{if(e.key==='Enter')conferir();});
$('dica').addEventListener('click',()=>{$('retorno').textContent='💡 '+exercicios[atual].dica;});
$('proximo').addEventListener('click',()=>{
 atual=Math.min(exercicios.length-1,atual+1);mostrar();});
fetch('/api/demo').then(r=>r.json()).then(d=>{
 exercicios=d.demo.exercicios;
 $('pilulas').innerHTML=exercicios.map((e,i)=>
  '<button data-i="'+i+'" title="'+esc(e.titulo)+'">'+(i+1)+'</button>').join('');
 document.querySelectorAll('#pilulas button').forEach(b=>
  b.addEventListener('click',()=>{atual=+b.dataset.i;mostrar();}));
 mostrar();
});
</script></body></html>
"##;
