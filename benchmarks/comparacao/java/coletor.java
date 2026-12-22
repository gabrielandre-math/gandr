// Mesmo programa de benchmarks/coletor.gandr: anéis e pares de objetos em
// ciclo, abandonados para o coletor da JVM liberar.
//
// A segunda coluna da saída não é comparável (ver a versão em Python): o
// programa imprime o número do Gandr para a saída conferir.
import java.util.ArrayList;

public class coletor {
    static final class No {
        long valor;
        No proximo;

        No(long v) {
            valor = v;
        }
    }

    public static void main(String[] args) {
        ArrayList<No> vivos = new ArrayList<>();
        long soma = 0;
        for (int rodada = 1; rodada <= 1000; rodada++) {
            No primeiro = new No(0);
            No atual = primeiro;
            for (int i = 1; i < 500; i++) {
                No n = new No(i);
                atual.proximo = n;
                atual = n;
            }
            atual.proximo = primeiro;
            for (int i = 1; i <= 200; i++) {
                No a = new No(i);
                No b = new No(-i);
                a.proximo = b;
                b.proximo = a;
                soma = soma + a.proximo.valor;
            }
            if (rodada % 250 == 0) {
                vivos.add(primeiro);
            }
        }
        System.gc();
        System.out.println(soma + " 12006 " + vivos.size() + " " + vivos.get(0).proximo.valor);
    }
}
