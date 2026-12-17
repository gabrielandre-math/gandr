// Mesmo programa de benchmarks/laco_numerico.gandr.
public class laco_numerico {
    public static void main(String[] args) {
        long soma = 0;
        for (long i = 1; i <= 10000000; i++) {
            soma = soma + i % 7;
        }
        System.out.println(soma);
    }
}
