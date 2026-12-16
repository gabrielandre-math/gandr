import { createRoot } from 'react-dom/client';
import '@fontsource-variable/jetbrains-mono';
import './estilo.css';
import { App } from './App';

createRoot(document.getElementById('raiz')!).render(<App />);
