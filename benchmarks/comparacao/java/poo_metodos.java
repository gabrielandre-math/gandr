// Mesmo programa de benchmarks/poo_metodos.gandr.
public class poo_metodos {
    static class Forma {
        final String nome;

        Forma(String nome) {
            this.nome = nome;
        }

        double area() {
            return 0.0;
        }

        double dobro() {
            return 2 * area();
        }
    }

    static class Retangulo extends Forma {
        final double largura;
        final double altura;

        Retangulo(double l, double a) {
            super("retângulo");
            largura = l;
            altura = a;
        }

        @Override
        double area() {
            return largura * altura;
        }
    }

    static class Circulo extends Forma {
        final double raio;

        Circulo(double r) {
            super("círculo");
            raio = r;
        }

        @Override
        double area() {
            return 3.0 * raio * raio;
        }
    }

    public static void main(String[] args) {
        Forma[] formas = {new Retangulo(2, 3), new Circulo(1), new Retangulo(1, 1), new Circulo(2)};
        double total = 0.0;
        for (int i = 1; i <= 250000; i++) {
            for (Forma f : formas) {
                total = total + f.dobro();
            }
        }
        // como o Gandr escreve um real: 11000000.0
        System.out.println(new java.math.BigDecimal(total).setScale(1, java.math.RoundingMode.HALF_EVEN).toPlainString());
    }
}
