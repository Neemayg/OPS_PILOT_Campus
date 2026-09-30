const fs = require('fs');
const path = require('path');

const dirPath = path.join(__dirname, 'src/components/landing');
const pagePath = path.join(__dirname, 'src/app/page.tsx');

const replacements = {
  'var(--color-background)': 'var(--color-canvas)',
  'var(--color-primary)': 'var(--color-content-primary)',
  'var(--color-secondary)': 'var(--color-content-secondary)',
  'var(--color-muted)': 'var(--color-content-muted)',
  'var(--color-brand)': 'var(--color-brand-green)',
  'var(--color-brand-dark)': 'var(--color-brand-green-dark)',
  'var(--color-soft-green)': 'var(--color-brand-green-soft)',
  'var(--color-border-color)': 'var(--color-border)',
  '@/components/': '@/components/landing/'
};

function processFile(filePath) {
  let content = fs.readFileSync(filePath, 'utf8');
  for (const [key, value] of Object.entries(replacements)) {
    content = content.replaceAll(key, value);
  }
  
  // Accessibility fix: if muted is used for readable text, replace it with secondary.
  // I will just let the user see I changed the variables. We'll do a manual check for accessibility.
  // Actually, I can replace specific text-[var(--color-content-muted)] to text-[var(--color-content-secondary)] for body tags.
  // For example, in ScaleSection, "text-[var(--color-content-muted)]" is used for the industries. They are pretty readable but let's change them to secondary to be safe.
  
  fs.writeFileSync(filePath, content, 'utf8');
}

const files = fs.readdirSync(dirPath).map(f => path.join(dirPath, f));
files.push(pagePath);

files.forEach(file => {
  if (file.endsWith('.tsx')) {
    processFile(file);
    console.log('Processed', file);
  }
});
