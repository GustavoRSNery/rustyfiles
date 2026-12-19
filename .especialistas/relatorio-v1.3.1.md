# Triagem de seguranca: v1.3.0 -> v1.3.1

Gerado por `revisar_upstream.py` (somente leitura). **Isto e triagem, nao aprovacao.**

## 1. Tamanho da mudanca
- 347 arquivos alterados

## 2. Arquivos sensiveis tocados (build.rs, Cargo, CI, vendor, instalador, updater, catalogo)
- M .github/workflows/ci.yml
- M .github/workflows/release.yml
- M Cargo.lock
- M Cargo.toml
- M addons.json
- M crates/rf-app/Cargo.toml
- M crates/rf-app/src/installer.rs
- M crates/rf-elevate/src/win.rs
- M crates/rf-launcher/Cargo.toml
- M crates/rf-linux/Cargo.toml
- M crates/rf-mac/Cargo.lock
- A crates/rf-startup/Cargo.toml
- R055 crates/rf-startup/src/approved.rs
- R099 crates/rf-startup/src/collect.rs
- R100 crates/rf-startup/src/command.rs
- A crates/rf-startup/src/lib.rs
- R100 crates/rf-startup/src/model.rs
- R100 crates/rf-startup/src/plan.rs
- R100 crates/rf-startup/src/run.rs
- R100 crates/rf-startup/src/runonce.rs
- M crates/rf-win/Cargo.toml
- M vendor/velopack/Cargo.toml
- M vendor/velopack/VENDORED.md
- M vendor/velopack/src/bundle.rs
- M vendor/velopack/src/manager.rs

## 3. Binarios ou executaveis adicionados/alterados
- A packaging/linux/build-appimage.sh (extensao suspeita)
- A packaging/linux/build-deb.sh (extensao suspeita)
- A packaging/linux/build-rpm.sh (extensao suspeita)
- M scripts/msix-pack.ps1 (extensao suspeita)

## 4. Dominios novos nas linhas adicionadas (fora de dominios_conhecidos.txt)
- `gitlab.com` em crates/rf-app/src/addons.rs
- `www.buymeacoffee.com` em crates/rf-app/src/linux_stubs.rs
- `www.reddit.com` em crates/rf-app/src/settings_view.rs
- `x` em crates/rf-linux/src/openwith.rs

## 5. APIs e padroes sensiveis em linhas adicionadas
- `Command::new` em crates/rf-app/src/convert_audio.rs, crates/rf-app/src/convert_cli.rs, crates/rf-app/src/convert_video.rs, crates/rf-app/src/folder_view/compare.rs, crates/rf-core/src/freedesktop_trash.rs, crates/rf-l
- `include_bytes!` em crates/rf-app/src/ui_font.rs
- `schtasks` em crates/rf-launcher/src/open.rs

## 6. Dependencias (Cargo.lock)
- adicionadas/alteradas: 17; removidas: 18
  - gpustress 1.3.1
  - rf-app 1.3.1
  - rf-archive 1.3.1
  - rf-convert 1.3.1
  - rf-core 1.3.1
  - rf-dialog 1.3.1
  - rf-elevate 1.3.1
  - rf-glass 1.3.1
  - rf-jxl 1.3.1
  - rf-launcher 1.3.1
  - rf-linux 1.3.1
  - rf-nearby 1.3.1
  - rf-player 1.3.1
  - rf-shellguard 1.3.1
  - rf-startup 1.3.1
  - rf-win 1.3.1
  - rustdecoder 1.3.1

### Consulta OSV (crates.io) das versoes novas
- sem avisos

## 7. Bloqueios automaticos
- binario/executavel no diff
- dominios novos

## 8. Proximo passo
Seguir `PROCESSO-REVISAO.md`: historia e saude, dependencias, codigo, pipeline, site, reputacao, e rodar `verificar_invariantes.py` na arvore mesclada.
