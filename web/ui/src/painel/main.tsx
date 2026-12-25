import { createRoot } from 'react-dom/client';
import '@fontsource-variable/jetbrains-mono';
import '../estilo.css';
import './painel.css';
import '../turmas/turmas.css';
import '../turmas/mensagens.css';
import { Painel } from './Painel';

createRoot(document.getElementById('raiz')!).render(<Painel />);
