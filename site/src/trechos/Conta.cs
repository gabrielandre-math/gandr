class Conta {
    public string Titular;
    protected double saldo = 0.0;

    public Conta(string titular) {
        this.Titular = titular;
    }

    public void Depositar(double valor) {
        if (valor <= 0) { throw new System.ArgumentException("valor inválido"); }
        this.saldo += valor;
    }

    public string Extrato {
        get { return $"{this.Titular}: R$ {this.saldo:F2}"; }
    }
}

class Poupanca : Conta {
    public double Taxa;

    public Poupanca(string titular, double taxa) : base(titular) {
        this.Taxa = taxa;
    }

    public void RenderJuros() {
        this.saldo += this.saldo * this.Taxa;
    }
}

public class Programa {
    public static void Main() {
        var p = new Poupanca("Ana", 0.01);
        p.Depositar(150.0);
        p.RenderJuros();
        System.Console.WriteLine(p.Extrato);
    }
}
