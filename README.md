# Pacman Notifier

Notificador de atualizações do pacman para Arch Linux que fica na bandeja do sistema
(StatusNotifierItem sobre D-Bus), com suporte a KDE, GNOME, Cinnamon, XFCE, LXQt, MATE
e barras como a do Hyprland/Sway.

<p align="center">
  <img src="assets/pacman-updates.png" width="96" alt="Pac-Man vermelho de boca aberta: há atualizações">
  <img src="assets/pacman-ok.png" width="96" alt="Pac-Man verde de boca fechada: sistema atualizado">
</p>

## Funcionalidades

- Verifica atualizações com `checkupdates` (sem segurar o lock do pacman), com fallback
  para `pacman -Qu`.
- Ícone Pac-Man na bandeja: vermelho com a boca aberta quando há atualizações, verde com
  a boca fechada quando está tudo em dia. O estado também é distinguível pela forma, não
  só pela cor.
- O ícone mastiga enquanto uma verificação está em andamento.
- Menu na bandeja: lista de pacotes, verificar agora, configurações (notificações, lista
  de pacotes, intervalo) e sobre.
- Notificação desktop quando o conjunto de atualizações muda (funciona também sem
  bandeja, ex.: GNOME puro).
- Verificação periódica (padrão: 1 hora), configurável.

## Compatibilidade

| Ambiente | Bandeja |
|---|---|
| KDE Plasma | SNI nativo |
| GNOME | requer a extensão AppIndicator (senão: notificações) |
| Cinnamon | SNI |
| XFCE (4.16+) | SNI |
| LXQt / MATE | SNI |
| Hyprland / Sway / i3 | via barra com tray SNI (ex.: Waybar) |

O protocolo usado é o StatusNotifierItem, então qualquer host SNI funciona.

## Requisitos

- Arch Linux (ou derivado) com `pacman`
- `pacman-contrib` para o `checkupdates` (recomendado)
- `kdialog` (KDE) ou `zenity` (demais DEs) para os diálogos de configuração e sobre

## Compilando

```sh
cargo build --release
./target/release/pacman-notifier
```

## Uso

```
pacman-notifier [--once] [--interval SEGUNDOS]
```

- `--once`: verifica uma vez, imprime o resultado e sai.
- `--interval SEGUNDOS`: intervalo entre verificações (sobrepõe a configuração).

## Configuração

`~/.config/pacman-notifier/config.toml` (ou `$XDG_CONFIG_HOME/pacman-notifier/config.toml`):

```toml
interval_secs = 3600       # mínimo 60
notify = true             # notificações desktop
show_package_list = true  # submenu com os pacotes
```

Também editável pelo menu da bandeja, com aplicação imediata.

## Desenvolvimento

```sh
cargo test
```
