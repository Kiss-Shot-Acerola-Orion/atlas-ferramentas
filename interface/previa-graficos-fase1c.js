import './previa-graficos-fase1c.css';
import iniciar, { simular_produto } from './src/wasm/motor_wasm.js';

// Cenário fixo da prévia, calculado pelo motor existente, sem modificar fórmulas.
const bloco = document.querySelector('.grafico').closest('.bloco');
bloco.className = 'graficos-novos';
bloco.innerHTML = '<div class="cabecalho"><h2>Quanto cada opção rende</h2><button class="ajuda" title="Os quatro painéis usam a mesma escala e os mesmos depósitos. Separar as curvas evita que títulos próximos se escondam.">?</button></div>'
  + '<p class="nota">Uma curva por título. Mesma escala para comparar com clareza.</p>'
  + '<div class="opcoes-grafico"><div class="modos-grafico" role="group" aria-label="O que mostrar nos gráficos"><button aria-pressed="true" data-modo="ganho">Ganho líquido</button><button aria-pressed="false" data-modo="saldo">Saldo total</button></div><p class="periodo-grafico" aria-live="polite">Vencimento · 12 meses</p></div>'
  + '<div class="paineis" aria-label="Comparação da evolução dos títulos"></div>'
  + '<div class="rodape-graficos"><span>Total aplicado <strong>R$ 10.000,00</strong></span><span>Início → 12 meses · todos os painéis na mesma escala</span></div>'
  + '<p class="ajuda-grafico">Passe o mouse, toque no gráfico ou use as setas para consultar o mesmo mês nos quatro títulos. Os valores já descontam impostos e custódia estimada.</p>';

const series = [
  { campo:'liquido', nome:'Sua simulação', cor:'--accent-text', marca:'●', forma:'circulo' },
  { campo:'poupanca', nome:'Poupança', cor:'--muted', marca:'■', forma:'quadrado' },
  { campo:'tesouro_selic', nome:'Tesouro Selic', cor:'--ok', marca:'▲', forma:'triangulo' },
  { campo:'cdb', nome:'CDB 100% do CDI', cor:'--erro', marca:'◆', forma:'losango' },
];
const reais = valor => valor.toLocaleString('pt-BR', { style:'currency', currency:'BRL' });
let pontos = [], selecionado = 12, modo = 'ganho';

function marcador(serie, x, y) {
  if(serie.forma==='quadrado') return '<rect x="'+(x-4)+'" y="'+(y-4)+'" width="8" height="8"/>';
  if(serie.forma==='triangulo') return '<path d="M'+x+' '+(y-5)+'l5 10h-10Z"/>';
  if(serie.forma==='losango') return '<path d="M'+x+' '+(y-5)+'l5 5l-5 5l-5 -5Z"/>';
  return '<circle cx="'+x+'" cy="'+y+'" r="4.5"/>';
}

function desenhar() {
  if(!pontos.length) return;
  bloco.querySelector('.periodo-grafico').textContent = selecionado===12 ? 'Vencimento · 12 meses' : selecionado===0 ? 'Início' : selecionado+' '+(selecionado===1?'mês':'meses');
  const piso = modo==='ganho' ? 0 : 9800, teto = modo==='ganho' ? 1200 : 11200;
  for(const [indice, serie] of series.entries()) {
    const painel = bloco.querySelector('[data-serie="'+indice+'"]');
    const svg = painel.querySelector('svg');
    const largura = svg.clientWidth, altura = 180, esquerda = 49, direita = largura-12;
    const x = i => esquerda+i/12*(direita-esquerda);
    const valor = p => modo==='ganho' ? p[serie.campo]-p.aplicado : p[serie.campo];
    const y = numero => 141-(numero-piso)/(teto-piso)*124;
    const atual = pontos[selecionado];
    painel.querySelector('.valor-serie strong').textContent = reais(valor(atual));
    painel.querySelector('.valor-serie span').textContent = modo==='ganho' ? 'de ganho líquido' : 'de saldo líquido';
    svg.setAttribute('viewBox','0 0 '+largura+' '+altura);
    svg.setAttribute('aria-valuenow',selecionado);
    svg.setAttribute('aria-valuetext',selecionado+' meses, '+reais(valor(atual)));
    const linha = pontos.map((p,i)=>x(i)+','+y(valor(p))).join(' ');
    const area = 'M'+x(0)+' 141L'+linha.replaceAll(' ', 'L')+'L'+x(12)+' 141Z';
    const marcas = [piso,(piso+teto)/2,teto];
    svg.innerHTML = marcas.map(n=>'<line x1="'+esquerda+'" x2="'+direita+'" y1="'+y(n)+'" y2="'+y(n)+'" stroke="var(--line)"/><text x="'+(esquerda-8)+'" y="'+(y(n)+4)+'" text-anchor="end">'+n.toLocaleString('pt-BR')+'</text>').join('')
      + (modo==='saldo'?'<rect x="'+esquerda+'" y="'+y(10000)+'" width="'+(direita-esquerda)+'" height="'+(141-y(10000))+'" fill="var(--line)"/><line x1="'+esquerda+'" x2="'+direita+'" y1="'+y(10000)+'" y2="'+y(10000)+'" stroke="var(--line-2)" stroke-dasharray="3 3"/>':'')
      + '<path d="'+area+'" fill="var('+serie.cor+')" fill-opacity=".10"/>'
      + '<polyline points="'+linha+'" fill="none" stroke="var('+serie.cor+')" stroke-width="'+(indice===0?4:3)+'" stroke-linecap="round" stroke-linejoin="round"/>'
      + '<line x1="'+x(selecionado)+'" x2="'+x(selecionado)+'" y1="13" y2="144" stroke="var(--line-2)" stroke-dasharray="3 4"/>'
      + '<g fill="var('+serie.cor+')" stroke="var(--bg)" stroke-width="1.5">'+marcador(serie,x(selecionado),y(valor(atual)))+'</g>'
      + [0,6,12].map(i=>'<text x="'+x(i)+'" y="168" text-anchor="'+(i===0?'start':i===12?'end':'middle')+'">'+(i===0?'Início':i===12?'1 ano':'6 meses')+'</text>').join('');
  }
}

try {
  await iniciar();
  const resultado = simular_produto('cdb','prefixado','10000','','12','meses','','','12','13,65','4,63','13,75','0,1691',true);
  try {
    for(let i=0;i<resultado.pontos_len();i++) {
      const p = resultado.ponto(i);
      try { pontos.push({ dia:p.dia, aplicado:p.aplicado, liquido:p.liquido, poupanca:p.poupanca, tesouro_selic:p.tesouro_selic, cdb:p.cdb }); }
      finally { p.free(); }
    }
  } finally { resultado.free(); }
  bloco.querySelector('.paineis').innerHTML = series.map((s,i)=>'<section class="painel-serie '+(i===0?'principal':'')+'" data-serie="'+i+'" style="--cor-serie:var('+s.cor+')"><div class="nome-serie"><i>'+s.marca+'</i>'+s.nome+(i===0?'<small>CDB prefixado</small>':'')+'</div><div class="valor-serie"><strong></strong><span></span></div><svg role="slider" tabindex="0" aria-label="Período do gráfico de '+s.nome+'" aria-valuemin="0" aria-valuemax="12" aria-valuenow="12"></svg></section>').join('');
  for(const svg of bloco.querySelectorAll('svg')) {
    const escolher = e => {
      const limites=svg.getBoundingClientRect();
      selecionado=Math.max(0,Math.min(12,Math.round((e.clientX-limites.left-49)/(limites.width-61)*12)));
      desenhar();
    };
    svg.addEventListener('pointermove', e=>{ if(e.pointerType==='mouse'||e.buttons) escolher(e); });
    svg.addEventListener('pointerdown', escolher);
    svg.addEventListener('keydown', e=>{
      if(!['ArrowLeft','ArrowRight','Home','End'].includes(e.key)) return;
      e.preventDefault();
      selecionado=e.key==='Home'?0:e.key==='End'?12:Math.max(0,Math.min(12,selecionado+(e.key==='ArrowLeft'?-1:1)));
      desenhar();
    });
  }
  for(const botao of bloco.querySelectorAll('[data-modo]')) botao.onclick=()=>{
    modo=botao.dataset.modo;
    for(const outro of bloco.querySelectorAll('[data-modo]')) outro.setAttribute('aria-pressed',outro===botao);
    bloco.querySelector('.rodape-graficos span:last-child').textContent=modo==='saldo'?'Área cinza: depósitos · eixo de R$ 9.800 a R$ 11.200':'Início → 12 meses · todos os painéis na mesma escala';
    desenhar();
  };
  desenhar();
  window.addEventListener('resize',desenhar);
} catch(erro) {
  bloco.querySelector('.paineis').textContent='Não foi possível carregar o cenário da prévia.';
  console.error(erro);
}

const botoesRendimento = document.querySelectorAll('.rendimento button');
botoesRendimento[0].textContent='82,5%';
botoesRendimento[1].textContent='17,5%';
for(const [i,linha] of document.querySelectorAll('.comparacao .linha b').entries()) if(i>0) linha.classList.add('positivo');
document.querySelector('.referencia').insertAdjacentHTML('afterend','<div class="escala-comparacao"><span>−R$ 170</span><span>Sua simulação · zero</span><span>+R$ 170</span></div>');
document.querySelector('.inflacao-barra span:first-child').textContent='4,63%';
document.querySelector('.inflacao-barra span:last-child').textContent='5,27 p.p.';
