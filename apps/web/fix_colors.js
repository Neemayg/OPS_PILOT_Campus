const fs = require('fs');
const path = require('path');

const componentsDir = path.join(__dirname, 'src/components/landing');

function replaceInFile(fileName, from, to) {
  const filePath = path.join(componentsDir, fileName);
  if (!fs.existsSync(filePath)) return;
  let content = fs.readFileSync(filePath, 'utf8');
  content = content.replaceAll(from, to);
  fs.writeFileSync(filePath, content, 'utf8');
}

// Replace muted with secondary on light background components
['WedgeSection.tsx', 'ScaleSection.tsx', 'OperationalStory.tsx', 'GovernanceSection.tsx', 'TechnicalSection.tsx'].forEach(file => {
  replaceInFile(file, 'var(--color-content-muted)', 'var(--color-content-secondary)');
});

// For dark background sections, use text-white/70 instead of muted token
replaceInFile('MemorySection.tsx', 'text-[var(--color-content-muted)]', 'text-white/70');
replaceInFile('FinalCTA.tsx', 'text-[var(--color-content-muted)]', 'text-white/70');

console.log("Colors fixed");
