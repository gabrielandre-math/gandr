// O desenho pequeno de cada peça na barra do editor UML: a própria notação da
// UML em miniatura, com o traço da cor do texto.

const P = { fill: 'none', stroke: 'currentColor', strokeWidth: 1.3, strokeLinejoin: 'round' as const, strokeLinecap: 'round' as const };
const C = { fill: 'currentColor', stroke: 'none' };

export function Glifo({ forma }: { forma: string }) {
  let corpo: React.ReactNode;
  switch (forma) {
    case 'classe':
      corpo = (
        <>
          <rect x="3" y="3" width="14" height="14" {...P} />
          <path d="M3 8h14M3 12.5h14" {...P} />
        </>
      );
      break;
    case 'interface':
      // a notação de pirulito da interface fornecida
      corpo = <path d="M10 6.5m-3.5 0a3.5 3.5 0 1 0 7 0a3.5 3.5 0 1 0 -7 0 M10 10v7" {...P} />;
      break;
    case 'enumeracao':
      corpo = (
        <>
          <rect x="3" y="3" width="14" height="14" {...P} />
          <path d="M3 8h14" {...P} />
          <path d="M6 11.2h.01M6 14.3h.01" {...P} strokeWidth={2.2} />
          <path d="M8.5 11.2h5.5M8.5 14.3h4" {...P} />
        </>
      );
      break;
    case 'estereotipo':
      corpo = (
        <>
          <rect x="3" y="3" width="14" height="14" {...P} />
          <path d="M3 9h14" {...P} />
          <path d="M8.2 4.6L6.6 6 8.2 7.4M10 4.6L8.4 6 10 7.4M10 4.6l1.6 1.4L10 7.4M11.8 4.6l1.6 1.4-1.6 1.4" {...P} strokeWidth={1} />
        </>
      );
      break;
    case 'metaclasse':
      corpo = (
        <>
          <rect x="3" y="3" width="14" height="14" {...P} />
          <path d="M3 8h14M7 12.5h6" {...P} />
        </>
      );
      break;
    case 'no_objeto':
      corpo = (
        <>
          <rect x="2.5" y="6" width="15" height="8" {...P} />
          <path d="M6.5 10h7" {...P} />
        </>
      );
      break;
    case 'objeto':
      corpo = (
        <>
          <rect x="3" y="4" width="14" height="12" rx="1" {...P} />
          <path d="M6 9h8M3 11.5h14" {...P} />
        </>
      );
      break;
    case 'pacote':
      corpo = <path d="M3 17V4h6v3h8v10z M3 7h6" {...P} />;
      break;
    case 'nota':
      corpo = <path d="M4 3h9l3 3v11H4z M13 3v3h3" {...P} />;
      break;
    case 'componente':
      corpo = (
        <>
          <rect x="4" y="3" width="13" height="14" {...P} />
          <path d="M2.5 6.5h4v2.5h-4z M2.5 11h4v2.5h-4z" {...P} />
        </>
      );
      break;
    case 'bola':
      corpo = <path d="M3 10h7 M10 10m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0" {...P} />;
      break;
    case 'soquete':
      corpo = <path d="M3 10h6 M15 4a6 6 0 0 0 0 12" {...P} />;
      break;
    case 'artefato':
      corpo = <path d="M5 3h7l4 4v10H5z M12 3v4h4" {...P} />;
      break;
    case 'porta':
      corpo = <rect x="6.5" y="6.5" width="7" height="7" {...P} />;
      break;
    case 'parte':
      corpo = <rect x="2.5" y="6" width="15" height="8" {...P} />;
      break;
    case 'colaboracao':
      corpo = <ellipse cx="10" cy="10" rx="8" ry="5" {...P} strokeDasharray="2.5 2" />;
      break;
    case 'no_implantacao':
      corpo = <path d="M3 7l3-3h11v10l-3 3H3z M3 7h11v10 M14 7l3-3" {...P} />;
      break;
    case 'ator':
    case 'linha_vida_ator':
      corpo = <path d="M10 6.2a2.2 2.2 0 1 0 0-.01 M10 8.5v4.5 M6 10h8 M10 13l-3 4 M10 13l3 4" {...P} />;
      break;
    case 'caso_uso':
      corpo = <ellipse cx="10" cy="10" rx="8" ry="5" {...P} />;
      break;
    case 'sistema':
    case 'particao':
      corpo = (
        <>
          <rect x="3" y="3" width="14" height="14" {...P} />
          <path d={forma === 'particao' ? 'M3 7h14' : 'M5.5 6.5h5'} {...P} />
        </>
      );
      break;
    case 'inicial':
      corpo = <circle cx="10" cy="10" r="5" {...C} />;
      break;
    case 'final':
      corpo = (
        <>
          <circle cx="10" cy="10" r="6.5" {...P} />
          <circle cx="10" cy="10" r="3.8" {...C} />
        </>
      );
      break;
    case 'final_fluxo':
      corpo = <path d="M10 10m-6.5 0a6.5 6.5 0 1 0 13 0a6.5 6.5 0 1 0 -13 0 M5.4 5.4l9.2 9.2 M14.6 5.4l-9.2 9.2" {...P} />;
      break;
    case 'acao':
    case 'acao_chamada':
      corpo = (
        <>
          <rect x="2.5" y="5" width="15" height="10" rx="3.5" {...P} />
          {forma === 'acao_chamada' && <path d="M13 11.5v2.5 M11 14v-1.2h4V14" {...P} />}
        </>
      );
      break;
    case 'decisao':
    case 'escolha':
      corpo = <path d="M10 3l7 7-7 7-7-7z" {...P} />;
      break;
    case 'barra':
      corpo = <rect x="3" y="8.5" width="14" height="3" rx="1" {...C} />;
      break;
    case 'envio':
      corpo = <path d="M3 5h10l4 5-4 5H3z" {...P} />;
      break;
    case 'recepcao':
      corpo = <path d="M3 5h14v10H3l4-5z" {...P} />;
      break;
    case 'estado':
      corpo = <rect x="2.5" y="5" width="15" height="10" rx="4" {...P} />;
      break;
    case 'historico':
      corpo = (
        <>
          <circle cx="10" cy="10" r="6.5" {...P} />
          <path d="M8 7v6M12 7v6M8 10h4" {...P} />
        </>
      );
      break;
    case 'terminar':
      corpo = <path d="M5 5l10 10M15 5L5 15" {...P} />;
      break;
    case 'linha_vida':
      corpo = (
        <>
          <rect x="4" y="2.5" width="12" height="5" {...P} />
          <path d="M10 7.5v10" {...P} strokeDasharray="2 2" />
        </>
      );
      break;
    case 'ativacao':
      corpo = (
        <>
          <path d="M10 2v16" {...P} strokeDasharray="2 2" />
          <rect x="8" y="5" width="4" height="10" {...P} fill="var(--superficie)" />
        </>
      );
      break;
    case 'fragmento':
    case 'ref':
    case 'moldura':
      corpo = (
        <>
          <rect x="2.5" y="3" width="15" height="14" {...P} />
          <path d="M2.5 7.5h6l1.5-1.5V3" {...P} />
        </>
      );
      break;
    case 'linha_tempo':
      corpo = <path d="M2.5 6h5v8h5V6h5" {...P} />;
      break;
    default:
      corpo = <rect x="3" y="4" width="14" height="12" {...P} />;
  }
  return (
    <svg className="glifo-uml" width="20" height="20" viewBox="0 0 20 20" aria-hidden>
      {corpo}
    </svg>
  );
}
