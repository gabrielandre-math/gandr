// Mesmo programa de benchmarks/poo_campos.gandr.
import java.util.ArrayList;

public class poo_campos {
    static final class Ponto {
        long x;
        long y;

        Ponto(long x, long y) {
            this.x = x;
            this.y = y;
        }
    }

    static final class Particula {
        Ponto pos = new Ponto(0, 0);
        Ponto vel = new Ponto(1, 2);
    }

    public static void main(String[] args) {
        ArrayList<Particula> ps = new ArrayList<>();
        for (int i = 1; i <= 100; i++) {
            ps.add(new Particula());
        }
        for (int passo = 1; passo <= 10000; passo++) {
            for (Particula p : ps) {
                p.pos.x = p.pos.x + p.vel.x;
                p.pos.y = p.pos.y + p.vel.y;
                if (p.pos.x > 1000) {
                    p.pos.x = 0;
                }
            }
        }
        long soma = 0;
        for (Particula p : ps) {
            soma = soma + p.pos.x + p.pos.y;
        }
        System.out.println(soma);
    }
}
