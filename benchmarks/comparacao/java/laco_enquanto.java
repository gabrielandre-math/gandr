// Mesmo programa de benchmarks/laco_enquanto.gandr.
public class laco_enquanto {
    static long contar(long n) {
        long i = 0;
        long acumulado = 0;
        while (i < n) {
            if (i % 3 == 0) {
                acumulado += i;
            } else {
                acumulado -= 1;
            }
            i += 1;
        }
        return acumulado;
    }

    public static void main(String[] args) {
        System.out.println(contar(10000000));
    }
}
