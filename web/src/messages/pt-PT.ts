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
  dialog: {
    cancel: 'Cancelar',
  },
  errors: {
    unexpected:
      'Não foi possível concluir a operação. Tente de novo; se o problema continuar, reinicie a aplicação.',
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
    name: 'Nome',
    type: 'Tipo',
    transactions: 'Movimentos',
    types: {
      checking: 'Conta à ordem',
      credit_card: 'Cartão de crédito',
    },
  },
  openFromStart: {
    title: 'Abra a aplicação a partir do endereço mostrado no arranque.',
    hint: 'O endereço completo é mostrado no terminal pelo comando que inicia a aplicação (scripts/start). Muda sempre que a aplicação é iniciada.',
  },
  notResponding: {
    title: 'A aplicação deixou de responder — volte a iniciá-la.',
  },
} as const;
