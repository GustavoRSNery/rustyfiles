# AJUSTES-ESPECIALISTAS

Projeto: **rustyfiles** (aplicativo principal, fork de gelenmedya/rustyfiles).

## Diretriz de uso (Rede Especialistas)

- **Uso somente interno.** Este fork não é distribuído a terceiros.
- **Atualização automática desligada** (`auto_update = false`, `beta_updates = false`, `addons_auto_update = false`). Nenhuma atualização vem do upstream sem revisão nossa.
- **Nenhum add-on liga automaticamente.** Só os dois escolhidos (Downloads/HyperDownload e Terminal/inalterm) são instalados, e de forma manual.
- Sem helper de administrador e sem integrações de shell ligadas por padrão.
- Plano: corrigir os itens abaixo em paralelo ao uso interno e, depois de corrigidos e revisados, **passar a usar a nossa versão** (build próprio deste fork) no lugar do binário do upstream.
- Origem da análise: auditoria estática de segurança de 18/12/2026 (versão v1.3.0, commit e8df0b4). Nenhum achado Crítico ou Alto no código do aplicativo principal; os itens são de endurecimento.

## Ajustes necessários (prioridade: A alta, M média, B baixa)

| Id | Gravidade | Prio | O que ajustar | Onde (upstream) |
|----|-----------|------|---------------|-----------------|
| C1 | Médio | A | O atualizador confia só na conta GitHub do autor. Apontar a fonte de atualização para os releases deste fork, assinar nossos builds e fixar a versão; manter `auto_update=false` por padrão. | `crates/rf-app/src/installer.rs:319`, `vendor/velopack/src/manager.rs:556-577`, `settings.rs:2278` |
| C2 | Médio | A | Add-ons são baixados e executados com sha256 vindo de `addons.json` na branch main. Apontar `MANIFEST_URL` para um manifesto nosso, fixado por commit; recusar http e caminho local no manifesto. | `crates/rf-app/src/addons.rs:21,503,608-694` |
| C3 | Médio | A | O instalador liga integrações invasivas por padrão: troca dos diálogos Abrir/Salvar por COM em HKCU, gerenciador de arquivos padrão e captura de janelas do Explorer. Deixar tudo desligado por padrão e opt-in. | `dialog_reg.rs:10-33`, `installer.rs:63-66,97-113,715-750`, `default_fm.rs`, `explorer_catch.rs` |
| C4 | Médio | M | Helper de administrador: copiado de pasta gravável pelo usuário sem checar assinatura; o pipe aceita qualquer processo do mesmo usuário; `usbstop` sem confirmação. Instalar o helper em pasta protegida, validar assinatura/hash e autenticar o cliente do pipe. | `admin_helper.rs:101-106`, `rf-elevate/src/win.rs:146-174,1109-1134`, `rf-elevate/src/lib.rs:145-147` |
| C5 | Baixo | B | Iniciar com o Windows usa chave Run mais tarefa agendada; opcional Winlogon\Shell em HKCU. Manter desligado e documentar. | `dialogs.rs:92-198`, `shell_switch.rs` |
| C6 | Baixo | B | Muito `unsafe`/FFI; `rustdecoder` grava por ponteiro bruto. Revisar e fuzzar. | `crates/rustdecoder` |
| C7 | Baixo | M | Extração pedida pelo usuário sem limite de bytes (risco de zip bomb). Impor limite/razão de compressão. | `crates/rf-archive/src/lib.rs:126` |
| C8 | Baixo | M | `PRIVACY.md` omite a checagem do catálogo de add-ons a cada 6 h, o calendário iCal da Dock e o POST do teste de velocidade. Fazer essas chamadas desligáveis e documentar. | `addons_page.rs:397-425`, `dock/cal_feed.rs`, `bench_view.rs:303-430` |
| C9 | Info | B | Teste de velocidade envia POST para o domínio do projeto. Opt-in explícito. | `bench_view.rs` |
| C10 | Info | B | Ferry (LAN, QUIC com mTLS) vem desligado; manter. | `crates/rf-nearby` |
| C11 | Info | B | Hooks de teclado de baixo nível só para Espaço/Esc; sem registro de teclas. Manter e revisar. | `rf-win` |
| C12 | Info | B | Mensagem nativa do HyperDownload gravada em HKCU. | add-on |
| D1 | Médio | M | Dependência `zip 8.6.0` (puxada pelo Velopack) com avisos no OSV; atualizar. Também avisos em heapless, chrono, ttf-parser, rustybuzz, bincode, derivative, paste e yaml-rust. | `Cargo.lock` |
| D2 | Médio | M | Binários publicados não são assinados. Assinar os nossos builds com certificado da empresa e publicar hashes. | pipeline de release |
| D3 | Médio | M | Dependência por git no fork `gelenmedya/rf-gpui` (criado em 16/12/2026, sem histórico). Fixar o commit auditado e espelhar no nosso GitHub. | `Cargo.toml` |

## Já verificado e sem problema

Sem exfiltração, sem backdoor, sem ofuscação, sem injeção de thread remota, sem executável dentro do repositório; `build.rs` só roda git ou gera recursos; defesas contra zip-slip boas. Binário v1.3.0 compilado a partir da tag tem as mesmas importações do binário publicado.

## Status em 18/12/2026

Trabalho feito na branch `ajustes-especialistas` (commit 88196ca), a partir da tag v1.3.0. Ainda **não** está na `main`: depende de revisão independente e de teste.

| Id | Status | Observação |
|----|--------|------------|
| C1 | Parcial | `auto_update` agora vem desligado por padrão. A fonte de atualização continua apontando para o upstream; falta trocar para releases nossos assinados. A cópia em uso é portátil e não tem `Update.exe`, então o atualizador não roda. |
| C2 | Feito (branch) | `MANIFEST_URL` aponta para o `addons.json` deste fork, que lista só HyperDownload e inalterm. Manifesto e download por http simples são recusados (exceto a própria máquina). Pendente: fixar o manifesto por commit. |
| C3 | Feito (branch) | Instalador e primeira execução não ligam mais os diálogos Abrir/Salvar, o gerenciador padrão nem a captura do Explorer. Testes de `installer.rs` atualizados; a suíte completa ainda não foi executada. |
| C4 | Pendente | Helper de administrador não é instalado na nossa cópia. Corrigir antes de qualquer uso do helper. |
| C5 | Aceito | Desligado por padrão; não usado. |
| C6 | Pendente | Revisão de `unsafe` e fuzzing. |
| C7 | Aceito | Extração pedida pelo usuário sem limite é intencional (tem progresso e Cancelar). Previews já têm limite. |
| C8 | Parcial | Checagem do catálogo em segundo plano só roda com a atualização de add-ons ligada. O calendário da Dock só consulta quando o usuário informa uma URL. Falta atualizar o `PRIVACY.md`. |
| C9 | Aceito | O POST só ocorre quando o usuário compartilha o resultado. |
| C10 a C12 | Aceito | Sem mudança. |
| D1 | Pendente | Atualizar `zip` e demais dependências com aviso. |
| D2 | Pendente | Assinar builds com certificado da empresa. |
| D3 | Pendente | Espelhar e fixar o `rf-gpui` auditado. |

### Atualização de 19/12/2026

- **Linha de trabalho:** a branch `ajustes-especialistas` (base v1.3.0, a versão auditada) e a tag `v1.3.0-especialistas.1` (commit bdde67b). A `main` deste fork continua sendo o upstream mais recente, não auditado, e **não** recebeu estas mudanças de código; por isso a branch não foi mesclada. Usar a tag.
- **Revisão independente feita.** Achados corrigidos: filtro de http por prefixo (aceitava `127.0.0.1.exemplo.com`), redirecionamento de https para http, atualização do app ainda apontando para o upstream, e fonte local vinda de manifesto remoto (UNC). Agora o programa só aceita https a cada salto; fonte e notas de versão vêm deste fork; caminho local só em teste ou por variável de ambiente.
- **Catálogo:** o `addons.json` da `main` foi reduzido a HyperDownload e inalterm, que é o que o binário lê.
- **Ainda pendente:** espelhar os zips dos add-ons neste fork (hoje baixam do GitHub do autor, protegidos por sha256); fixar o manifesto por commit; lista de temas ainda do upstream; suíte de testes não executada; C4, C6, D1 a D3.

### Atualização de 19/12/2026 (2): testes e esteira de revisão

- **Suíte de testes executada:** 1926 passaram, 0 falharam, 18 ignorados (manuais, dependem de rede). Mais 3 testes de garantia do fork (sem atualização automática por padrão, fonte de atualização só no fork, http só para a própria máquina). Nada foi gravado no perfil do usuário durante os testes.
- **Esteira de revisão de versões do autor** em `.especialistas/` (branch `ajustes-especialistas`): `PROCESSO-REVISAO.md`, `verificar_invariantes.py` (10 garantias que uma versão nova não pode desfazer), `revisar_upstream.py` (triagem automática) e `nova_versao.py` (cria a branch `revisao/<tag>` e abre PR com relatório, sem compilar nem publicar). Os GitHub Actions continuam desligados de propósito: os workflows herdados do autor rodariam com permissões nossas.
- **Proteção da branch `ajustes-especialistas`:** sem push forçado e sem exclusão; mudanças entram por pull request.
- **Atualização automática:** continua desligada até existir o passo 6 do processo (build próprio, assinatura da empresa e release publicado só após aprovação). Depois disso `auto_update` pode voltar a `true`, ajustando junto a regra em `invariantes.json`.
- **Add-ons:** HyperDownload e inalterm também receberam a esteira (`.especialistas/`) na `main` dos forks; a última versão revisada é v0.2.1 e v0.1.7. Atualizar o sha256 no `addons.json` só depois da revisão do passo 4.7.

### Atualização de 19/12/2026 (3): dependências (D1)

Consulta ao OSV das versões travadas no `Cargo.lock`, com quem puxa cada uma:

| Pacote | Aviso | Quem puxa | Decisão |
|--------|-------|-----------|---------|
| zip 8.6.0 (13 avisos, corrigidos na 9.0.0) | extração de zip (escrita fora da pasta, bits SUID, DoS) | só o Velopack (vendor), que abre os pacotes de atualização | Aceito por ora: só é alcançado ao aplicar uma atualização, e a fonte é este fork. O aplicativo em si usa zip 9.9.0, sem avisos. Corrigir ao portar o vendor para zip 9 e testar a atualização. |
| derivative 2.2.0 | sem manutenção | Velopack | Aceito (informativo). |
| heapless 0.8.0 (9 avisos, corrigidos na 0.9.4) | uso após liberação em estruturas específicas | `flacenc` (conversão para FLAC) | Aceito: só roda ao converter áudio do próprio usuário. Corrigir quando o `flacenc` atualizar. |
| chrono, ttf-parser, rustybuzz, bincode, paste, yaml-rust | "sem manutenção" (informativo, sem falha conhecida, sem versão corrigida) | app, fontes, syntect, gpui | Aceito. Reavaliar a cada revisão de versão. |

Nenhuma dessas pendências tem correção simples sem trocar de versão maior, o que exigiria testar caminhos que não conseguimos exercitar aqui.

### Primeira execução real da esteira: upstream v1.3.1 (publicado em 19/12/2026)
- `nova_versao.py` rodou: o merge deu conflito exatamente nos 5 arquivos que alteramos (`addons.json`, `addons.rs`, `addons_page.rs`, `installer.rs`, `settings.rs`), e o verificador de garantias reprovou o resultado. Ou seja, a esteira não deixa a versão nova sobrescrever as correções.
- Triagem: 347 arquivos; nenhuma dependência de terceiros nova (só as versões dos crates internos); sem pacote malicioso no OSV; os "binários" apontados são scripts de empacotamento Linux.
- Revisão independente do diff concluída: **integrar com ressalvas**, sem achado Crítico ou Alto. Ressalvas aplicadas: catálogo mantido só com HyperDownload e inalterm 0.1.7 (RustyEQ fora; hashes do HyperTask e do inalterm no catálogo novo não adotados); zips não baixados nesta revisão não foram verificados.
- Integrado na branch `ajustes-especialistas` (PR 1) e marcado como `v1.3.1-especialistas.1`. Build release ok; suíte do rf-app: 2029 passaram, 0 falharam; as 10 garantias do fork presentes. O v1.3.1 também resolve o aviso do zip 8.6.0 do Velopack embutido (passou para zip 9).
- Não verificado: binários dos add-ons, comparação com o release oficial v1.3.1, leitura linha a linha de toda a interface.
