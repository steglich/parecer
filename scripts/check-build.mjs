// Confere o index.html gerado: estilo embutido quebra o layout na versão instalada.
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

const file = fileURLToPath(new URL('../dist/parecer/browser/index.html', import.meta.url));

function fail(message) {
  console.error(`check-build: ${message}`);
  process.exit(1);
}

let html;
try {
  html = readFileSync(file, 'utf8');
} catch (e) {
  fail(`não foi possível ler ${file}: ${e.message}`);
}

const found = ['<style', 'media="print"'].filter((pattern) => html.includes(pattern));
if (found.length) {
  fail(
    `encontrado ${found.join(' e ')} em ${file}.\n` +
      'No release, o Tauri põe um nonce no CSP, o navegador passa a ignorar \'unsafe-inline\' ' +
      'e os estilos dos componentes são bloqueados, quebrando o layout.\n' +
      'Confira se `inlineCritical: false` está na configuração production do angular.json.',
  );
}
