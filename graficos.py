import matplotlib.pyplot as plt
import pandas as pd


df = pd.read_csv(
    "tempos.txt",
    header=None,
    names=["bits", "tempo_chave", "tempo_brute", "tempo_pollard"],
    skipinitialspace=True,
)

df_brute = df[df["tempo_brute"] > 0]
df_pollard = df[df["tempo_pollard"] > 0]

fig, axes = plt.subplots(1, 3, figsize=(18, 5))

axes[0].plot(
    df["bits"], df["tempo_chave"], marker="o", color="#1f77b4", linewidth=2
)
axes[0].set_title("Tempo de Geração de Chaves")
axes[0].set_xlabel("Número de Bits (p e q)")
axes[0].set_ylabel("Tempo (segundos)")
axes[0].grid(True, linestyle="--", alpha=0.6)

axes[1].plot(
    df_brute["bits"],
    df_brute["tempo_brute"],
    marker="s",
    color="#d62728",
    linewidth=2,
)
axes[1].set_title("Fatoração: Força Bruta (tempo > 0)")
axes[1].set_xlabel("Número de Bits (p e q)")
axes[1].set_ylabel("Tempo (segundos)")
axes[1].grid(True, linestyle="--", alpha=0.6)

axes[2].plot(
    df_pollard["bits"],
    df_pollard["tempo_pollard"],
    marker="^",
    color="#2ca02c",
    linewidth=2,
)
axes[2].set_title("Fatoração: Pollard's Rho (tempo > 0)")
axes[2].set_xlabel("Número de Bits (p e q)")
axes[2].set_ylabel("Tempo (segundos)")
axes[2].grid(True, linestyle="--", alpha=0.6)

plt.tight_layout()
plt.savefig("graficos_rsa.png", dpi=300)