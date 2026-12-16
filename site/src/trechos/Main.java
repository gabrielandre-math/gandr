class Conta {
    public String titular;
    protected double saldo = 0.0;

    public Conta(String titular) {
        this.titular = titular;
    }

    public void depositar(double valor) {
        if (valor <= 0) { throw new IllegalArgumentException("valor inválido"); }
        this.saldo += valor;
    }

    public String getExtrato() {
        return String.format("%s: R$ %.2f", this.titular, this.saldo);
    }
}

class Poupanca extends Conta {
    public double taxa;

    public Poupanca(String titular, double taxa) {
        super(titular);
        this.taxa = taxa;
    }

    public void renderJuros() {
        this.saldo += this.saldo * this.taxa;
    }
}

public class Main {
    public static void main(String[] args) {
        Poupanca p = new Poupanca("Ana", 0.01);
        p.depositar(150.0);
        p.renderJuros();
        System.out.println(p.getExtrato());
    }
}
