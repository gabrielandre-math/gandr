import './antigos';
import { createRoot } from 'react-dom/client';
import '@fontsource-variable/jetbrains-mono';
import '@fontsource-variable/fira-code/wght.css';
import '@fontsource-variable/source-code-pro/wght.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import '@fontsource/ibm-plex-mono/latin-600.css';
import '@fontsource-variable/inter/wght.css';
import '@fontsource-variable/ibm-plex-sans/wght.css';
import './estilo.css';
import { App } from './App';
import { ligarSemInternet } from './offline';
import { semZoomSozinho } from './telefone';

semZoomSozinho();
createRoot(document.getElementById('raiz')!).render(<App />);
ligarSemInternet();
