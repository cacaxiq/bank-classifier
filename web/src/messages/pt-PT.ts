/** Every text the person reads, in pt-PT. */
export const ptPT = {
  product: {
    name: 'Classificador Bancário',
  },
  shell: {
    skip: 'Saltar para o conteúdo',
    menu: 'Menu',
    navigation: 'Navegação principal',
  },
  navigation: {
    groups: {
      daily: 'Dia a dia',
      analysis: 'Análise',
      setup: 'Organização',
    },
    entries: {
      transactions: 'Movimentos',
      import: 'Importar',
      groups: 'Grupos',
      report: 'Relatório',
      evolution: 'Evolução',
      categories: 'Categorias',
      rules: 'Regras',
      accounts: 'Contas',
      history: 'Histórico',
      settings: 'Definições',
    },
  },
  message: {
    info: 'Informação:',
    success: 'Concluído:',
    warning: 'Atenção:',
    danger: 'Erro:',
    close: 'Fechar mensagem',
  },
  money: {
    in: 'Entrada:',
    out: 'Saída:',
  },
  table: {
    loading: '(a carregar…)',
    empty: 'Não há nada para mostrar.',
  },
  file: {
    none: 'Nenhum ficheiro escolhido',
    choose: 'Escolher ficheiro',
    change: 'Trocar ficheiro',
  },
  dialog: {
    cancel: 'Cancelar',
  },
  errors: {
    unexpected:
      'Não foi possível concluir a operação. Tente de novo; se o problema continuar, feche a aplicação, inicie-a outra vez e abra o novo endereço.',
    retry: 'Tentar de novo',
  },
  loading: 'A carregar…',
  months: [
    'janeiro',
    'fevereiro',
    'março',
    'abril',
    'maio',
    'junho',
    'julho',
    'agosto',
    'setembro',
    'outubro',
    'novembro',
    'dezembro',
  ],
  firstRun: {
    title: 'Bem-vindo ao Classificador Bancário',
    lede: 'Para importar um extrato, crie primeiro a conta a que ele pertence.',
    name: 'Nome da conta',
    nameHint: 'por exemplo, "Conta à ordem CGD"',
    type: 'Tipo de conta',
    submit: 'Criar conta',
    submitting: 'A criar…',
    nameMissing: 'Indique um nome para a conta.',
    nameTooLong: 'O nome da conta pode ter até 80 caracteres.',
    nameTaken: 'Já existe uma conta com esse nome.',
  },
  accounts: {
    title: 'Contas',
    import: 'Importar ficheiro',
    name: 'Nome',
    type: 'Tipo',
    transactions: 'Movimentos',
    types: {
      checking: 'Conta à ordem',
      credit_card: 'Cartão de crédito',
    },
  },
  import: {
    title: 'Importar',
    file: {
      heading: '1. Ficheiro',
      account: 'Conta',
      accountHint: 'A conta a que este extrato pertence.',
      chooseAccount: 'Escolha a conta',
      accountMissing: 'Escolha uma conta.',
      field: 'Ficheiro de extrato (CSV)',
      hint: 'Exporte os movimentos no site do seu banco, em formato CSV.',
      missing: 'Escolha um ficheiro.',
      changed: 'O ficheiro foi alterado ou já não está no mesmo sítio. Escolha-o de novo.',
      submit: 'Continuar',
      submitting: 'A ler…',
    },
    columns: {
      heading: '2. Colunas',
      recognised: 'Reconhecemos as colunas deste ficheiro. Confirme ou altere antes de importar.',
      unknown: 'Indique as colunas do ficheiro.',
      ignored: {
        one: 'A tabela começa na linha {row}. 1 linha fora da tabela (dados da conta e rodapé) foi ignorada e não é guardada.',
        other:
          'A tabela começa na linha {row}. {count} linhas fora da tabela (dados da conta e rodapé) foram ignoradas e não são guardadas.',
      },
      date: 'Coluna da data',
      description: 'Coluna da descrição',
      amount: 'Coluna do montante',
      choose: 'Escolha a coluna',
      raw: 'Primeiras linhas do ficheiro',
      unnamed: 'Sem coluna',
      reading: 'Como vai ser lido',
      leftOut: '{reason}: a linha {row} não vai ser importada.',
      submit: 'Importar',
      submitting: 'A importar…',
    },
    row: {
      date: 'Data',
      description: 'Descrição',
      amount: 'Montante',
    },
    reasons: {
      date_unreadable: 'Data ilegível',
      amount_unreadable: 'Montante ilegível',
      description_missing: 'Descrição em falta',
    },
    result: {
      heading: '3. Resultado',
      imported: { one: '1 movimento importado.', other: '{count} movimentos importados.' },
      leftOut: { one: '1 linha não foi importada:', other: '{count} linhas não foram importadas:' },
      row: 'Linha',
      reason: 'Motivo',
      content: 'Conteúdo',
      showAll: 'Mostrar todas as linhas',
      accounts: 'Ver contas',
      again: 'Importar outro ficheiro',
    },
    problems: {
      file_too_large:
        'O ficheiro tem mais de 10 MB ou demasiadas linhas. Exporte um período mais curto no seu banco e tente de novo.',
      file_not_readable:
        'Não foi possível ler este ficheiro como CSV. No seu banco, exporte os movimentos em formato CSV e tente de novo.',
      no_readable_rows:
        'Nenhuma linha pôde ser lida com estas colunas. Verifique a escolha das colunas.',
      mapping_invalid: 'Escolha três colunas diferentes.',
    },
  },
  openFromStart: {
    title: 'Abra a aplicação a partir do endereço mostrado no arranque.',
    hint: 'O endereço completo é mostrado no terminal pelo comando que inicia a aplicação (scripts/start). Muda sempre que a aplicação é iniciada.',
  },
  notResponding: {
    title: 'A aplicação deixou de responder.',
    newAddress:
      'Inicie-a de novo e abra o endereço que aparece no terminal. O endereço muda em cada arranque, por isso esta página já não volta a funcionar: pode fechá-la.',
    importing:
      'Se estava a importar um ficheiro, confirme se os movimentos já entraram antes de o importar outra vez.',
  },
} as const;
