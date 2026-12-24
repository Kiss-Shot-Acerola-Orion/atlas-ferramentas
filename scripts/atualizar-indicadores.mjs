// Consulta as 4 séries do SGS/BCB e atualiza dados/indicadores.json se houver novidade válida.
// Se qualquer série falhar ou devolver dados inválidos, o arquivo atual não é alterado.
import { readFile, writeFile } from "node:fs/promises";
import { fileURLToPath } from "node:url";
import { coletarIndicadoresBcb, indicadoresIguais } from "./lib/indicadores-bcb.mjs";

const caminhoJson = fileURLToPath(new URL("../dados/indicadores.json", import.meta.url));
const forcar = process.argv.includes("--forcar");

async function principal() {
  let atual = null;
  try {
    atual = JSON.parse(await readFile(caminhoJson, "utf8"));
  } catch {
    atual = null;
  }

  const novo = await coletarIndicadoresBcb();

  if (!forcar && atual && indicadoresIguais(atual, novo)) {
    console.log(`Nenhuma mudança nos indicadores (consulta em ${novo.consultado_em}).`);
    return;
  }

  await writeFile(caminhoJson, `${JSON.stringify(novo, null, 2)}\n`, "utf8");
  console.log(`Indicadores atualizados em dados/indicadores.json (${novo.consultado_em}):`);
  for (const [chave, item] of Object.entries(novo.indicadores)) {
    console.log(`  - ${chave}: ${item.valor} (ref. ${item.data})`);
  }
}

principal().catch((erro) => {
  console.error("Erro ao atualizar indicadores (arquivo anterior mantido):", erro.message);
  process.exitCode = 1;
});
