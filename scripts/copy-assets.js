const fs = require('fs');
const path = require('path');

const srcDir = path.join(__dirname, '..', 'src', 'renderer');
const distDir = path.join(__dirname, '..', 'dist', 'renderer');

fs.mkdirSync(distDir, { recursive: true });

const filesToCopy = [
  'index.html',
  'styles.css',
  'settings.html',
  'settings.css',
  'icon.png'
];

for (const file of filesToCopy) {
  const srcFile = path.join(srcDir, file);
  const destFile = path.join(distDir, file);
  if (fs.existsSync(srcFile)) {
    fs.copyFileSync(srcFile, destFile);
  } else {
    console.warn(`Warning: source file not found: ${srcFile}`);
  }
}

console.log('Assets copied successfully to dist/renderer/');
