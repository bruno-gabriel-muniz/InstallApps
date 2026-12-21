# 02 • Aplique a revisão editorial

Use documentacao.patch ao lado deste arquivo. Na raiz do projeto, execute git apply --stat e git apply --check com o caminho do patch. Se compatível, aplique com git apply. Se houver divergência, incorpore os trechos manualmente, preservando mudanças posteriores e evitando duplicações. Não substitua diretórios inteiros nem reverta o checkout.

Os três arquivos STAR são rascunhos para revisão de Bruno. Só insira os textos expressamente aprovados pelo número, dentro de uma seção recolhível do README sobre desenvolvimento com IA. Não altere o texto aprovado nem atribua ganhos percentuais sem comparação controlada. Sem aprovação, conclua o restante da documentação.

O patch foi escrito para 06e1e4b. Confira os rótulos de 01 e atualize exemplos e âncoras. O README deve explicar a motivação pessoal, o caminho Flatpak, a conversa com a IA, o erro, a correção, o histórico e a repetição em grupos. Use o exemplo do controle para ensinar a descrever o resultado esperado. Mostre como escolher a caixa e seus limites. Mantenha em destaque o caminho curto no Bazzite. Separe comandos da dev-box e do host. Deixe assinatura e recuperação avançada em seções próprias.

Leia os guias atuais em docs/user, o índice docs/README.md e as páginas técnicas alteradas. Simplifique trechos ainda densos quando puder preservar precisão. Confira também DOCS.md e CONTRIBUTING.md. Preserve diagramas Mermaid, evidências, diffs aprovados, textos originais de docs/prompts e propostas históricas. Não apresente planos futuros como recursos prontos. Verifique links, âncoras, exemplos com as opções reais do instalador e git diff --check. Revise o diff antes de commitar. Não adicione imagens.
