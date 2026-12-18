# BadumTss

Soundboard + modulador de voz para calls com os amigos (Discord, voice chat de jogo).
Busca sons ao vivo no [MyInstants](https://www.myinstants.com/pt/index/br/), toca com um clique ou atalho global e muda sua voz (Robô, Feminina) em tempo real.

Windows, macOS e Linux. Backend 100% Rust (Tauri 2), interface HTML/CSS.

## Como funciona

```
microfone ─► efeito de voz ─► + sons ─► microfone virtual ─► Discord / jogo
                                  └────► seus fones (monitor)
```

Discord e jogos só escutam **dispositivos de entrada**. Não existe jeito de "injetar" áudio no
microfone de outro app sem um dispositivo virtual. O BadumTss mixa seu mic com os efeitos e
toca tudo num **cabo virtual**, que você escolhe como microfone no Discord:

| Sistema | Microfone virtual | No Discord, escolha |
|---|---|---|
| Windows | [VB-CABLE](https://vb-audio.com/Cable/) (o instalador `.exe` oferece instalar) | `CABLE Output` |
| macOS | [BlackHole 2ch](https://existential.audio/blackhole/) | `BlackHole 2ch` |
| Linux | criado pelo próprio app (PulseAudio/PipeWire) | `BadumTss_Mic` |

Desligue a **supressão de ruído** do Discord (Krisp): ela trata os efeitos como ruído e apaga.

## Recursos

- Busca em tempo real no MyInstants (sem API pública: o app lê as páginas de busca do site). Busca vazia = "em alta no Brasil".
- **Meus sons**: favoritos com atalho global. Apertar o atalho de novo para o som.
- **Voz**: Robô (vocoder com sintetizador, tom ajustável) e Feminina (pitch + formantes separados, para não virar voz de esquilo). Atalho por modo; apertar de novo volta ao normal.
- Parar tudo com atalho, volumes de mic/efeitos/monitor, ouvir os efeitos e a própria voz.
- Sons ficam em cache local depois do primeiro download.

## Desenvolvimento

Requisitos: Rust estável, [Tauri CLI 2](https://v2.tauri.app/) (`cargo install tauri-cli --version "^2"`).
No Linux: `libwebkit2gtk-4.1-dev libasound2-dev libpulse-dev` (veja `.github/workflows/ci.yml`).

```sh
cargo tauri dev          # roda o app
cargo test --manifest-path src-tauri/Cargo.toml
```

A interface (`ui/`) também abre direto no navegador em modo prévia, com dados de exemplo.

```
src-tauri/src/
  audio.rs        motor de áudio (cpal): mic → voz → mix → saída virtual + monitor
  dsp.rs          efeitos de voz (LPC: robô/vocoder e feminina com formantes)
  myinstants.rs   busca e download no MyInstants
  config.rs       configuração persistida (JSON)
  lib.rs          comandos Tauri e atalhos globais
ui/               interface (HTML/CSS/JS, sem build)
```

## Release

Crie uma tag `v*` (ex.: `git tag v0.1.0 && git push --tags`). O workflow `release` gera um release
em rascunho com:

- Windows: instalador NSIS `.exe`, com o VB-CABLE embutido (baixado no CI, oferecido no fim da instalação).
- macOS: `.dmg` universal (Intel + Apple Silicon).
- Linux: `.deb` e `.AppImage`.

Os binários não são assinados: o Windows mostra o SmartScreen e o macOS pede "Abrir" com o botão direito na primeira vez.

## Limitações conhecidas

- Atalhos globais no Linux funcionam só no X11 (Wayland não permite).
- Um atalho global "prende" a tecla: prefira combinações com Ctrl/Alt/Shift.
- O MyInstants pode mudar o HTML do site; se a busca parar, o parser fica em `myinstants.rs`.

## Créditos

- Sons: [MyInstants](https://www.myinstants.com). Os direitos de cada som são dos respectivos autores.
- VB-CABLE é donationware da VB-Audio Software, distribuído junto com o instalador do Windows conforme os [termos da VB-Audio](https://vb-audio.com/Services/licensing.htm). Mais em https://vb-cable.com.
