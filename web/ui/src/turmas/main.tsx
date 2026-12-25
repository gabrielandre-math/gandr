import { createRoot } from 'react-dom/client';
import '../estilo.css';
import '../painel/painel.css';
import './turmas.css';
import './mensagens.css';
import { Turmas } from './Turmas';

createRoot(document.getElementById('raiz')!).render(<Turmas />);
