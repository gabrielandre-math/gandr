// Mesmo programa de benchmarks/funcoes.gandr: mapear, filtrar e reduzir com
// funções anônimas, e um contador guardado numa closure.
import java.util.ArrayList;
import java.util.List;
import java.util.function.LongSupplier;
import java.util.stream.Collectors;

public class funcoes {
    static LongSupplier criarContador() {
        long[] n = {0};
        return () -> ++n[0];
    }

    public static void main(String[] args) {
        LongSupplier proximo = criarContador();
        List<Long> v = new ArrayList<>();
        for (int i = 1; i <= 200000; i++) {
            v.add(proximo.getAsLong());
        }
        long total = 0;
        for (int rodada = 1; rodada <= 5; rodada++) {
            List<Long> dobrados = v.stream().map(x -> x * 2).collect(Collectors.toList());
            List<Long> pares = dobrados.stream().filter(x -> x % 4 == 0).collect(Collectors.toList());
            total = total + pares.stream().reduce(0L, (a, b) -> a + b);
        }
        System.out.println(total + " " + proximo.getAsLong());
    }
}
