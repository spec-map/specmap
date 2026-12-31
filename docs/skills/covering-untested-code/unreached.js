import { readFileSync } from 'node:fs';
import { argv, stdout } from 'node:process';

const area = argv[2] ?? '';
const report = JSON.parse(readFileSync('coverage/cli/coverage-final.json', 'utf8'));
const print = (text) => stdout.write(`${text}\n`);
const unique = (numbers) => [...new Set(numbers)].sort((a, b) => a - b).join(', ');

for (const [path, file] of Object.entries(report)) {
  const name = `src/${path.split('/src/').pop()}`;
  if (!name.includes(area)) continue;
  const lines = Object.entries(file.s)
    .filter(([, count]) => count === 0)
    .map(([id]) => file.statementMap[id].start.line);
  const branches = Object.entries(file.b).flatMap(([id, counts]) =>
    counts.flatMap((count, index) =>
      count === 0 ? [file.branchMap[id].locations[index].start.line] : [],
    ),
  );
  if (lines.length === 0 && branches.length === 0) continue;
  print(name);
  print(`  lines never reached: ${unique(lines) || 'none'}`);
  print(`  branches never taken, by line: ${unique(branches) || 'none'}`);
}

for (const row of readFileSync('coverage/tracer-uncovered.txt', 'utf8').split('\n')) {
  const [file, ranges] = row.split(': ');
  if (!ranges || !`ruby/${file}`.includes(area)) continue;
  print(`ruby/${file}`);
  print(`  lines never reached: ${ranges}`);
}
