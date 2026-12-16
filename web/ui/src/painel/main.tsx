import { createRoot } from 'react-dom/client';
import '@fontsource-variable/jetbrains-mono';
import '../estilo.css';
import './painel.css';
import { Painel } from './Painel';

createRoot(document.getElementById('raiz')!).render(<Painel />);
