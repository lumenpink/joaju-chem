# Especificação 9: Publicar Staticlibs sob Alias Latest

## Contexto e Objetivo
Assegurar que o workflow de CI do repositório `joaju-chem` publique os binários estáticos multiarch (`libjoaju_chem-x86_64-linux.a`, `libjoaju_chem-aarch64-linux.a` e `libjoaju_chem-x86_64-windows.a`) na Forgejo Generic Packages tanto sob a versão canônica integral (`${VERSION}`) quanto sob o alias `latest`, permitindo aos consumidores downstream consumir versões determinísticas ou a mais recente de forma consistente.

## Requisitos
1. No arquivo `.forgejo/workflows/ci.yml`, na etapa de publicação de Generic Packages, incluir o upload de cada artefato estático gerado para o endpoint com alias `latest`.
2. Utilizar parâmetros de upload consistentes (`--http1.1 --retry 3`).
3. Validar conformidade de pipeline e qualidade com `cccp check --strict`.

## Checklist DD-TDD
- [x] Fase 1 (Ticket): #9 criado
- [x] Fase 2 (Branch): `chore/9-publicar-staticlibs-sob-alias-latest`
- [x] Fase 3 (Spec): Elaborada
- [x] Fase 4 (Red Test): Teste automatizado falho para validação do alias latest
- [x] Fase 5 (Green Implement): Inclusão do upload para latest no ci.yml
- [x] Fase 6 (Refactor): Limpeza
- [x] Fase 7 (Mutation): Testes adversariais
- [x] Fase 8 (Quality Gate): Auditoria e conformidade estrita
- [x] Fase 9 (Finish): Encerramento com cccp close e merge
