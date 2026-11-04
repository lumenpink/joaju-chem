# Especificação Técnica - Ticket #12
## Assegurar Idempotência no Upload do Alias latest e Fallback ao Kombinat

### Contexto
No upload de bibliotecas estáticas compiladas (`libjoaju_chem-*.a`) para o Generic Packages do Forgejo sob o alias `latest`, se o artefato já existir na referida versão o Forgejo retorna HTTP 409 Conflict, fazendo com que o `curl -f` encerre com erro (código 22). Para contornar com idempotência sem mascarar erros no upload principal, executa-se a remoção prévia do artefato no alias `latest` antes do envio via PUT. Adicionalmente, adiciona-se o fallback para o gateway bridge Docker `172.17.0.1:4040` no despacho de notificação ao daemon Kombinat.

### Objetivos
1. Realizar remoção preventiva idempotente (`curl -s -X DELETE ... || true`) do arquivo sob o alias `latest` imediatamente antes da publicação via PUT.
2. Adicionar fallback do gateway `http://172.17.0.1:4040/api/cascade/dispatch` no step de notificação do Kombinat.
3. Assegurar testes automatizados em `tests/ci_pipeline_spec.rs` validando as salvaguardas de CI.

### Conclusão e Laudo de Fechamento (Fase 9)
Implementação completada com êxito. Todos os testes unitários, testes de integração de workflow e validações passaram sem ressalvas.
