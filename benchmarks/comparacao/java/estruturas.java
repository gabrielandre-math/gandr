// Mesmo programa de benchmarks/estruturas.gandr, com as estruturas escritas
// em Java do mesmo jeito que o módulo estruturas do Gandr as escreve:
// pilha e fila sobre um vetor (desenfileirar tira do começo, O(n)), heap
// binário com comparador, árvore AVL recursiva e tabela hash com
// encadeamento que dobra quando a carga passa de 0,75.
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Comparator;

public class estruturas {
    static final class Pilha<T> {
        final ArrayList<T> itens = new ArrayList<>();

        void empilhar(T x) {
            itens.add(x);
        }

        T desempilhar() {
            return itens.remove(itens.size() - 1);
        }

        boolean vazio() {
            return itens.isEmpty();
        }
    }

    static final class Fila<T> {
        final ArrayList<T> itens = new ArrayList<>();

        void enfileirar(T x) {
            itens.add(x);
        }

        T desenfileirar() {
            return itens.remove(0);
        }
    }

    static final class Heap<T extends Comparable<T>> {
        final ArrayList<T> itens = new ArrayList<>();
        final String tipo;
        final Comparator<T> comparador;

        Heap(String tipo, Comparator<T> comparador) {
            this.tipo = tipo;
            this.comparador = comparador;
        }

        void inserir(T x) {
            itens.add(x);
            subir(itens.size() - 1);
        }

        T removerTopo() {
            T topo = itens.get(0);
            T ultimo = itens.remove(itens.size() - 1);
            if (!itens.isEmpty()) {
                itens.set(0, ultimo);
                descer(0);
            }
            return topo;
        }

        boolean vazio() {
            return itens.isEmpty();
        }

        boolean vemAntes(T a, T b) {
            int c = comparador != null ? comparador.compare(a, b) : Integer.signum(a.compareTo(b));
            return tipo.equals("mínimo") ? c < 0 : c > 0;
        }

        void trocar(int i, int j) {
            T t = itens.get(i);
            itens.set(i, itens.get(j));
            itens.set(j, t);
        }

        void subir(int posicao) {
            int i = posicao;
            while (i > 0) {
                int pai = (i - 1) / 2;
                if (!vemAntes(itens.get(i), itens.get(pai))) {
                    break;
                }
                trocar(i, pai);
                i = pai;
            }
        }

        void descer(int posicao) {
            int i = posicao;
            int n = itens.size();
            while (true) {
                int esquerdo = 2 * i + 1;
                int direito = 2 * i + 2;
                int melhor = i;
                if (esquerdo < n && vemAntes(itens.get(esquerdo), itens.get(melhor))) {
                    melhor = esquerdo;
                }
                if (direito < n && vemAntes(itens.get(direito), itens.get(melhor))) {
                    melhor = direito;
                }
                if (melhor == i) {
                    break;
                }
                trocar(i, melhor);
                i = melhor;
            }
        }
    }

    static final class NoAVL {
        final long valor;
        NoAVL esquerda;
        NoAVL direita;
        int altura = 1;

        NoAVL(long valor) {
            this.valor = valor;
        }
    }

    static final class ArvoreAVL {
        NoAVL raiz;
        long rotacoes;
        long quantidade;

        void inserir(long x) {
            raiz = inserirEm(raiz, x);
        }

        boolean contem(long x) {
            NoAVL atual = raiz;
            while (atual != null) {
                if (x == atual.valor) {
                    return true;
                }
                atual = x < atual.valor ? atual.esquerda : atual.direita;
            }
            return false;
        }

        int alturaTotal() {
            return alt(raiz);
        }

        int alt(NoAVL n) {
            return n == null ? 0 : n.altura;
        }

        void atualizar(NoAVL no) {
            no.altura = 1 + Math.max(alt(no.esquerda), alt(no.direita));
        }

        int fator(NoAVL no) {
            return alt(no.esquerda) - alt(no.direita);
        }

        NoAVL girarDireita(NoAVL y) {
            NoAVL x = y.esquerda;
            y.esquerda = x.direita;
            x.direita = y;
            atualizar(y);
            atualizar(x);
            rotacoes += 1;
            return x;
        }

        NoAVL girarEsquerda(NoAVL x) {
            NoAVL y = x.direita;
            x.direita = y.esquerda;
            y.esquerda = x;
            atualizar(x);
            atualizar(y);
            rotacoes += 1;
            return y;
        }

        NoAVL equilibrar(NoAVL no) {
            atualizar(no);
            int f = fator(no);
            if (f > 1) {
                if (fator(no.esquerda) < 0) {
                    no.esquerda = girarEsquerda(no.esquerda);
                }
                return girarDireita(no);
            }
            if (f < -1) {
                if (fator(no.direita) > 0) {
                    no.direita = girarDireita(no.direita);
                }
                return girarEsquerda(no);
            }
            return no;
        }

        NoAVL inserirEm(NoAVL n, long x) {
            if (n == null) {
                quantidade += 1;
                return new NoAVL(x);
            }
            if (x < n.valor) {
                n.esquerda = inserirEm(n.esquerda, x);
            } else if (n.valor < x) {
                n.direita = inserirEm(n.direita, x);
            } else {
                return n;
            }
            return equilibrar(n);
        }
    }

    static int espalhar(Object chave, int capacidade) {
        long h = 0;
        for (byte b : String.valueOf(chave).getBytes(StandardCharsets.UTF_8)) {
            h = (h * 31 + (b & 0xff)) % capacidade;
        }
        return (int) h;
    }

    record Par(String chave, long valor) {}

    static final class TabelaHash {
        ArrayList<ArrayList<Par>> baldes = novosBaldes(8);
        long quantidade;
        long colisoes;

        static ArrayList<ArrayList<Par>> novosBaldes(int capacidade) {
            ArrayList<ArrayList<Par>> b = new ArrayList<>(capacidade);
            for (int i = 0; i < capacidade; i++) {
                b.add(new ArrayList<>());
            }
            return b;
        }

        void inserir(String chave, long valor) {
            ArrayList<Par> balde = baldes.get(espalhar(chave, baldes.size()));
            for (int i = 0; i < balde.size(); i++) {
                if (balde.get(i).chave().equals(chave)) {
                    balde.set(i, new Par(chave, valor));
                    return;
                }
            }
            if (!balde.isEmpty()) {
                colisoes += 1;
            }
            balde.add(new Par(chave, valor));
            quantidade += 1;
            if ((double) quantidade / baldes.size() > 0.75) {
                redimensionar(baldes.size() * 2);
            }
        }

        long obter(String chave) {
            for (Par par : baldes.get(espalhar(chave, baldes.size()))) {
                if (par.chave().equals(chave)) {
                    return par.valor();
                }
            }
            throw new IllegalArgumentException(chave);
        }

        void redimensionar(int capacidade) {
            ArrayList<ArrayList<Par>> antigos = baldes;
            baldes = novosBaldes(capacidade);
            for (ArrayList<Par> balde : antigos) {
                for (Par par : balde) {
                    baldes.get(espalhar(par.chave(), capacidade)).add(par);
                }
            }
        }
    }

    public static void main(String[] args) {
        Pilha<Long> p = new Pilha<>();
        Fila<Long> f = new Fila<>();
        for (long i = 1; i <= 20000; i++) {
            p.empilhar(i);
            f.enfileirar(i);
        }
        long s = 0;
        while (!p.vazio()) {
            s = s + p.desempilhar() - f.desenfileirar();
        }

        Heap<Long> h = new Heap<>("mínimo", null);
        long x = 7;
        for (int i = 1; i <= 10000; i++) {
            x = (x * 31 + 11) % 100003;
            h.inserir(x);
        }
        long anterior = -1;
        boolean emOrdem = true;
        while (!h.vazio()) {
            long t = h.removerTopo();
            if (t < anterior) {
                emOrdem = false;
            }
            anterior = t;
        }

        ArvoreAVL avl = new ArvoreAVL();
        for (long i = 1; i <= 5000; i++) {
            avl.inserir((i * 7919) % 10007);
        }
        long achados = 0;
        for (long i = 1; i <= 10000; i++) {
            if (avl.contem(i)) {
                achados += 1;
            }
        }

        TabelaHash th = new TabelaHash();
        for (int i = 1; i <= 5000; i++) {
            th.inserir("k" + i, i);
        }
        long somaTh = 0;
        for (int i = 1; i <= 5000; i++) {
            somaTh = somaTh + th.obter("k" + i);
        }

        System.out.println(s + " " + (emOrdem ? "verdadeiro" : "falso") + " " + avl.alturaTotal() + " "
                + achados + " " + somaTh);
    }
}
