/** Every text the person reads, in pt-PT. */
export const ptPT = {
  product: {
    name: 'Classificador Bancário',
  },
  shell: {
    skip: 'Saltar para o conteúdo',
    menu: 'Menu',
    navigation: 'Navegação principal',
    importFailed:
      'Não foi possível importar o ficheiro «{file}». Tente de novo: os movimentos que já existirem não são repetidos.',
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
    named: { in: 'Entrada', out: 'Saída' },
  },
  table: {
    loading: '(a carregar…)',
    empty: 'Não há nada para mostrar.',
  },
  noValue: { mark: '—', said: 'sem valor' },
  monthColumns: {
    frame: 'Gráfico com todos os meses, do mais antigo para o mais recente',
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
      'Não foi possível concluir a operação. Tente de novo; se o problema continuar, feche a janela do programa e abra-o outra vez com duplo clique: abre-se uma página nova.',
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
  },
  transactions: {
    title: 'Movimentos',
    import: 'Importar ficheiro',
    empty: 'Ainda não há movimentos. Importe um ficheiro de extrato.',
    account: {
      label: 'Conta',
      all: 'Todas as contas',
      unknown: 'Conta desconhecida',
    },
    summary: {
      heading: 'Resumo',
      balance: 'Receitas menos despesas',
      period: 'De {from} a {to}',
      day: 'Em {from}',
      income: 'Total de receitas',
      spending: 'Total de despesas',
      internalTransfers: {
        heading: 'Transferências internas (não contabilizadas)',
        count: 'Movimentos',
        in: 'Entradas',
        out: 'Saídas',
        why: 'É dinheiro entre as suas contas, ou o pagamento do cartão: não conta como receita nem como despesa.',
        cardMissing: 'As compras com o cartão só aparecem aqui depois de importar o extrato do cartão.',
        cardThere: 'As compras do cartão já contam, uma a uma, na conta do cartão. Contar também o pagamento seria contá-las duas vezes.',
        older: {
          one: '1 pagamento do cartão ({total}) é de antes de {date}: faltam as compras que pagou.',
          other: '{count} pagamentos do cartão ({total}) são de antes de {date}: faltam as compras desses meses.',
        },
        /** Not sure of which card they are: none is named. */
        olderAnyCard: {
          one: '1 pagamento do cartão ({total}) não está nos extratos de cartão que importou: podem faltar compras.',
          other:
            '{count} pagamentos do cartão ({total}) não estão nos extratos de cartão que importou: podem faltar compras.',
        },
        whyOlder: {
          question: 'Porquê?',
          card: 'O primeiro movimento de «{card}» é de {date}. Sem as compras anteriores, as despesas dessa altura parecem mais baixas do que foram. Para as completar, importe um extrato mais antigo do cartão.',
          anyCard:
            'Sem essas compras, as despesas dessa altura parecem mais baixas do que foram. Importe os extratos de cartão que faltam ou, se o cartão ainda não existe aqui, crie-o em «Contas».',
        },
      },
      uncategorized: {
        one: '1 movimento ainda não tem categoria. Já conta nos totais.',
        other: '{count} movimentos ainda não têm categoria. Já contam nos totais.',
      },
      categorize: { one: 'Categorizar este movimento', other: 'Categorizar estes movimentos' },
      spendingByCategory: 'Despesas por categoria',
      incomeByCategory: 'Receitas por categoria',
      noSpending: 'Ainda não há despesas.',
      noIncome: 'Ainda não há receitas.',
      total: 'Total',
    },
    list: {
      heading: 'Movimentos',
      count: { one: '1 movimento', other: '{count} movimentos' },
      date: 'Data',
      description: 'Descrição',
      amount: 'Montante',
      category: 'Categoria',
      account: 'Conta',
      notCounted: 'Não contabilizado',
      only: 'Só a categoria «{category}»',
      showAll: 'Mostrar todos os movimentos',
      allCategorized: 'Todos os movimentos têm categoria.',
      allCategorizedInAccount: 'Todos os movimentos desta conta têm categoria.',
      noneInCategory: 'Não há movimentos nesta categoria.',
      noneInCategoryAndAccount: 'Não há movimentos desta categoria nesta conta.',
      noneInAccount: 'Ainda não há movimentos nesta conta.',
      noneWithin: 'Não há movimentos nesta lista.',
      allCategorizedWithin: 'Todos os movimentos desta lista têm categoria.',
      groupGone: 'Este grupo já não existe: os movimentos dele foram eliminados.',
      sum: 'Total destes movimentos: {total}',
      toReport: 'Voltar ao relatório',
      toEvolution: 'Voltar à evolução',
      /** What a list reached from a figure is limited to, piece by piece. */
      within: {
        months: 'de {from} a {to}',
        since: 'desde {from}',
        until: 'até {to}',
        income: 'Receitas',
        spending: 'Despesas',
        counted: 'Receitas e despesas',
        fixed: 'Compromissos fixos',
        otherSpending: 'Outras despesas',
        notFixed: 'Sem compromissos fixos',
        in: 'Entradas',
        out: 'Saídas',
        group: 'Movimentos como «{description}»',
      },
    },
    order: {
      label: 'Ordenar por',
      most_repeated: 'Mais repetidos primeiro',
      newest: 'Mais recentes primeiro',
    },
    takenBack: {
      reordered:
        'As suas correções mudaram a ordem da lista. Voltámos atrás, aos movimentos que ainda não viu.',
      changedHere: 'As suas correções mudaram a lista. Voltámos atrás, aos movimentos que ainda não viu.',
      longList:
        'As suas correções mudaram a lista, por isso voltámos à primeira página, para que não lhe escape nenhum movimento.',
      changedElsewhere:
        'A lista mudou entretanto. Voltámos à primeira página para que não lhe escape nenhum movimento.',
    },
    category: {
      of: 'Categoria de {description}',
      kinds: {
        spending: 'Despesas',
        income: 'Receitas',
        internal_transfer: 'Transferências internas',
        uncategorized: 'Por categorizar',
      },
      manual: 'Definida manualmente',
      pending: 'Prima Enter para guardar',
      notSaved: 'Não foi possível guardar a categoria. Tente de novo.',
      gone: 'Este movimento já foi eliminado. A lista foi lida de novo.',
      categoryGone:
        'Essa categoria já não existe: foi eliminada noutra janela. O movimento ficou como estava. Escolha outra categoria.',
      createRule: 'Criar regra',
      createRuleFrom: 'Criar regra a partir de «{description}»',
      notOffered: 'Não foi possível preparar a regra. Tente de novo.',
    },
  },
  groups: {
    title: 'Grupos',
    lede: 'Os movimentos com a mesma descrição, juntos: quantos são, quanto somam e em que categoria estão. As transferências internas não entram.',
    filter: {
      period: 'Período',
      periods: { month: 'Um mês', range: 'Intervalo de meses', all: 'Tudo' },
      month: 'Mês',
      from: 'De',
      to: 'Até',
      direction: 'Movimentos',
      directions: { out: 'Saídas', in: 'Entradas' },
      /** For who does not see the choice: every month. */
      everyMonth: 'todos os meses',
    },
    /** What is shown now, said after a change. */
    shown: '{what}: {count}',
    list: {
      heading: { out: 'Saídas por grupo', in: 'Entradas por grupo' },
      count: { one: '1 grupo', other: '{count} grupos' },
      empty: 'Não há movimentos neste período.',
      name: 'Grupo',
      transactions: 'N.º de movimentos',
      unit: { one: 'movimento', other: 'movimentos' },
      total: 'Total',
      average: 'Média por movimento',
      averageShort: 'média',
      category: 'Categoria',
      mixed: 'várias',
    },
    choose: 'Escolher categoria',
    chooseFor: 'Escolher categoria para {name}',
    rule: {
      group: 'Grupo',
      beyond: 'A regra aplica-se a todos os meses e a todas as contas, e não só ao que está a ver.',
      /** Before it is created: what of the group it does not take, and what it takes besides. */
      leaves: {
        one: '1 dos {total} movimentos deste grupo fica de fora e não muda.',
        other: '{count} dos {total} movimentos deste grupo ficam de fora e não mudam.',
      },
      leavesAll: 'Nenhum movimento deste grupo muda com esta regra.',
      /** After either of them. */
      already: {
        one: '1 movimento deste grupo já está nesta categoria.',
        other: '{count} movimentos deste grupo já estão nesta categoria.',
      },
      others: {
        one: '1 dos que mudam não é deste grupo.',
        other: '{count} dos que mudam não são deste grupo.',
      },
      /** Afterwards. */
      left: {
        one: '1 movimento deste grupo ficou de fora e não mudou.',
        other: '{count} movimentos deste grupo ficaram de fora e não mudaram.',
      },
      seeGroup: 'Ver os movimentos deste grupo',
    },
    detail: {
      title: 'Grupo',
      back: 'Voltar aos grupos',
      figures: 'Totais do grupo',
      total: { out: 'Total de saídas', in: 'Total de entradas' },
      transactions: 'N.º de movimentos',
      average: 'Média por movimento',
      category: 'Categoria',
      none: {
        one: 'Este movimento ainda não tem categoria. Escolha uma e veja o que a regra muda, antes de a criar.',
        other: 'Nenhum destes movimentos tem categoria. Escolha uma e veja quais mudam, antes de criar a regra.',
      },
      /** Under the sentence about several categories. */
      some: {
        one: '1 ainda não tem nenhuma. Escolha uma e veja o que a regra muda, antes de a criar.',
        other: '{count} ainda não têm nenhuma. Escolha uma e veja quais mudam, antes de criar a regra.',
      },
      same: { one: 'Este movimento está em «{category}».', other: 'Todos estes movimentos estão em «{category}».' },
      mixed: 'Estes movimentos estão em várias categorias. A de cada um está na lista.',
      correct: 'Corrigir em Movimentos',
      heading: 'Movimentos',
      count: { one: '1 movimento', other: '{count} movimentos' },
      date: 'Data',
      description: 'Descrição',
      amount: 'Montante',
      account: 'Conta',
      nothing: 'Este grupo não tem movimentos nestes meses e nesta conta, ou passaram a ser transferências internas.',
    },
    toGroup: 'Voltar ao grupo',
  },
  report: {
    title: 'Relatório',
    of: 'Relatório de {month}',
    ofAccount: 'Relatório de {month}, {account}',
    month: 'Mês',
    previous: 'Mês anterior',
    next: 'Mês seguinte',
    nothingInMonth: 'Não há movimentos em {month}.',
    figures: 'Receitas e despesas de {month}',
    balance: 'Receitas menos despesas',
    income: 'Receitas',
    spending: 'Despesas',
    toKnow: 'A ter em conta neste mês',
    uncategorized: {
      one: '1 movimento por categorizar: {out} de saídas e {in} de entradas.',
      other: '{count} movimentos por categorizar: {out} de saídas e {in} de entradas.',
    },
    seeThese: { one: 'Ver este movimento', other: 'Ver estes movimentos' },
    /** An account that stopped before the others: this month can have less than there was. */
    behind: {
      credit_card: 'O cartão «{account}» só tem movimentos até {date}: podem faltar compras deste mês.',
      checking: 'A conta «{account}» só tem movimentos até {date}: podem faltar movimentos deste mês.',
    },
    spendingByCategory: 'Despesas por categoria',
    incomeByCategory: 'Receitas por categoria',
    noSpending: 'Não houve despesas neste mês.',
    noIncome: 'Não houve receitas neste mês.',
    category: 'Categoria',
    total: 'Total',
    groups: {
      heading: 'Onde gastou mais',
      onlyOut: 'O que saiu para cada sítio, sem descontar os reembolsos.',
      group: 'Grupo',
      count: 'N.º de movimentos',
      unit: { one: 'movimento', other: 'movimentos' },
    },
    fixed: {
      heading: 'Compromissos fixos',
      total: 'Compromissos fixos',
      other: 'Outras despesas',
      share: 'Compromissos fixos em percentagem das receitas',
      categories: 'Categorias que são compromissos fixos',
      none: 'Não houve compromissos fixos neste mês.',
    },
  },
  evolution: {
    title: 'Evolução',
    from: 'De',
    to: 'Até',
    category: 'Categoria',
    noCategory: 'Nenhuma',
    tooLong: 'Escolha no máximo 60 meses.',
    range: 'de {from} a {to}',
    oneMonth: 'em {from}',
    /** What is shown now, said after a change. */
    shown: 'Evolução {range}',
    months: 'Receitas e despesas por mês',
    monthsImage: 'Receitas e despesas por mês, {range}. Os valores estão na tabela a seguir.',
    categoryImage: '{category} por mês, {range}. Os valores estão na tabela a seguir.',
    categoryTable: '{category} por mês',
    month: 'Mês',
    income: 'Receitas',
    spending: 'Despesas',
    balance: 'Receitas menos despesas',
    total: 'Total',
    change: 'Diferença para o mês anterior',
    changeShare: 'Variação',
    /** An account that stopped before the others. */
    behind: {
      credit_card: 'O cartão «{account}» só tem movimentos até {date}: podem faltar as compras daí em diante.',
      checking: 'A conta «{account}» só tem movimentos até {date}: podem faltar as receitas e as despesas daí em diante.',
      /** A bill that was paid after it stopped and has no purchases: the proof that a statement is missing. */
      unmatchedPayment: 'Em {date} foi paga uma conta do cartão que não está nos ficheiros que importou.',
      importFor: 'para «{account}»',
      nothingMissing: {
        question: 'E se não faltar nada?',
        /** With that proof, importing the same file again changes nothing. */
        proven:
          'O pagamento de {date} mostra que falta um extrato do cartão. O aviso desaparece quando importar o ficheiro que o tem.',
        credit_card:
          'Importe outra vez o ficheiro mais recente deste cartão: mesmo que não traga movimentos novos, o aviso desaparece. Se o cartão está parado há mais de cinco semanas, desaparece sozinho cerca de três meses depois do último movimento, desde que a conta à ordem não tenha mais pagamentos dele.',
        checking:
          'Importe outra vez o ficheiro mais recente desta conta: mesmo que não traga movimentos novos, o aviso desaparece. Se a conta está parada há mais de cinco semanas, desaparece sozinho cerca de três meses depois do último movimento.',
        /** With nothing to compare with, it never goes away by itself. */
        onlyChecking:
          'Importe outra vez o ficheiro mais recente desta conta: mesmo que não traga movimentos novos, o aviso desaparece, a não ser que a conta esteja parada há mais de cinco semanas.',
      },
    },
    /** Beside a month, in the table and above the drawing. The dates have no year. */
    partial: {
      mark: 'Pode estar incompleto',
      from: 'desde {date}',
      until: 'até {date}',
      withoutCard: 'sem compras do cartão',
      /** When another card already has its purchases there. */
      withoutOther: 'sem compras de outro cartão',
      cardFrom: 'cartão desde {date}',
      accountUntil: { credit_card: 'cartão até {date}', checking: 'conta à ordem até {date}' },
      withoutChecking: 'sem movimentos de uma conta à ordem',
      /** In the middle, when no checking account has any there. */
      withoutAnyChecking: 'sem movimentos da conta à ordem',
    },
    uncategorized: {
      one: 'Há 1 movimento por categorizar neste período ({total}). Se for de «{category}», falta neste total.',
      other: 'Há {count} movimentos por categorizar neste período ({total}). Os que forem de «{category}» faltam neste total.',
    },
    seeUncategorized: { one: 'Ver este movimento', other: 'Ver estes movimentos' },
    /** On the drawing, where the card begins. */
    cardSince: 'Cartão desde {date}',
    cardsSince: 'Início de cada cartão',
    tooFew: 'São precisos pelo menos dois meses com movimentos para comparar.',
  },
  rules: {
    title: 'Regras',
    lede: 'As regras estão ordenadas da mais antiga para a mais recente. Quando várias regras correspondem ao mesmo movimento, aplica-se a mais antiga.',
    create: 'Nova regra',
    list: {
      heading: 'Lista de regras',
      count: { one: '1 regra', other: '{count} regras' },
      some: '{shown} de {count} regras',
      search: 'Procurar',
      category: 'Categoria',
      everyCategory: 'Todas as categorias',
      onlyOwn: { one: 'Só a que criei (1)', other: 'Só as que criei ({count})' },
      noneOwn:
        'Ainda não criou nenhuma regra. Estas vieram com a aplicação e já tratam dos movimentos mais comuns. Pode mudá-las como quiser.',
      nothingFound: 'Nenhuma regra corresponde à procura.',
      none: 'Não há regras. Os movimentos que importar ficam por categorizar até criar uma.',
      showAll: 'Mostrar todas as regras',
      order: 'Ordem',
      text: 'Texto',
      direction: 'Aplica-se a',
      decided: 'N.º de movimentos',
      decidedHint: 'Movimentos que esta regra decide',
      decidedUnit: { one: 'movimento', other: 'movimentos' },
      own: 'Criada por si',
      actions: 'Ações',
      change: 'Alterar',
      changeOf: 'Alterar a regra «{text}»',
      delete: 'Eliminar',
      deleteOf: 'Eliminar a regra «{text}»',
    },
    form: {
      new: 'Nova regra',
      change: 'Alterar regra',
      text: 'Texto',
      textHint: 'Aplica-se aos movimentos cuja descrição contém este texto.',
      category: 'Categoria',
      chooseCategory: 'Escolha a categoria',
      categoryMissing: 'Escolha uma categoria.',
      cancel: 'Cancelar',
      submit: 'Guardar regra',
      submitting: 'A guardar…',
      failed: 'Não foi possível guardar a regra. Tente de novo.',
    },
    saved: {
      changed: {
        one: 'Regra {rule} guardada. 1 movimento foi alterado.',
        other: 'Regra {rule} guardada. {count} movimentos foram alterados.',
      },
      nothingChanged: 'Regra {rule} guardada. Nenhum movimento mudou.',
      adviceNew: {
        one: 'Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esse movimento, altere ou elimine a regra mais antiga.',
        other:
          'Uma regra mais antiga tem sempre prioridade. Para que a nova regra se aplique a esses movimentos, altere ou elimine a regra mais antiga.',
      },
      adviceChanged: {
        one: 'Uma regra mais antiga tem sempre prioridade. Para que esta regra se aplique a esse movimento, altere ou elimine a regra mais antiga.',
        other:
          'Uma regra mais antiga tem sempre prioridade. Para que esta regra se aplique a esses movimentos, altere ou elimine a regra mais antiga.',
      },
    },
    deletion: {
      title: 'Eliminar a regra «{text}»?',
      decides: {
        one: 'Neste momento decide 1 movimento.',
        other: 'Neste momento decide {count} movimentos.',
      },
      counting: 'A contar os movimentos que decide…',
      notCounted: 'Não foi possível contar os movimentos que esta regra decide.',
      decidesNone: 'Neste momento não decide nenhum movimento.',
      effect:
        'Os movimentos que ela categorizou voltam a ser avaliados pelas outras regras; aplica-se a mais antiga que corresponder.',
      rest: 'Os que não corresponderem a nenhuma ficam por categorizar.',
      byHand: 'Os movimentos com categoria escolhida à mão ficam como estão.',
      final: 'Não é possível desfazer a eliminação.',
      starting:
        'Não é possível desfazer a eliminação. Esta regra veio com a aplicação: se a criar de novo, passa a contar como a mais recente.',
      submit: 'Eliminar regra',
      submitting: 'A eliminar…',
      failed: 'Não foi possível eliminar a regra. Tente de novo.',
      done: {
        one: 'Regra {rule} eliminada. 1 movimento foi alterado.',
        other: 'Regra {rule} eliminada. {count} movimentos foram alterados.',
      },
      doneNothing: 'Regra {rule} eliminada. Nenhum movimento mudou.',
    },
    /** In the place `{rule}` of the messages. */
    named: '«{text}» → {category}',
    gone: 'Esta regra já não existe.',
    /** After a rule was changed, deleted or undone: what it does not take with it. */
    left: {
      stay: {
        one: '1 movimento que escolheu à mão continua em «{category}».',
        other: '{count} movimentos que escolheu à mão continuam em «{category}».',
      },
      /** After the sentence about the movement corrected. */
      others: {
        one: 'Mais 1 movimento que escolheu à mão continua em «{category}».',
        other: 'Mais {count} movimentos que escolheu à mão continuam em «{category}».',
      },
      see: 'Ver os movimentos de «{category}»',
    },
    proposal: {
      title: 'Criar uma regra?',
      corrected: 'Movimento corrigido',
      text: 'Aplicar esta categoria a todos os movimentos cuja descrição contém:',
      submit: 'Criar regra',
      submitting: 'A criar…',
      decline: 'Não criar regra',
      failed: 'Não foi possível criar a regra. Tente de novo.',
    },
    tooShort: 'O texto da regra tem de ter pelo menos 3 caracteres.',
    noLetters: 'O texto da regra tem de ter letras ou algarismos.',
    direction: {
      label: 'Aplica-se a',
      in: 'Entradas',
      out: 'Saídas',
      both: 'Ambas',
    },
    preview: {
      matches: {
        one: 'Esta regra corresponde a 1 outro movimento existente.',
        other: 'Esta regra corresponde a {count} outros movimentos existentes.',
      },
      applies: {
        one: '1 passa para a categoria «{category}».',
        other: '{count} passam para a categoria «{category}».',
      },
      matchesAll: {
        one: 'Esta regra corresponde a 1 movimento existente.',
        other: 'Esta regra corresponde a {count} movimentos existentes.',
      },
      appliesToChosen: {
        one: '1 passa para a categoria que escolher.',
        other: '{count} passam para a categoria que escolher.',
      },
      stays: {
        one: '1 fica na categoria «{category}».',
        other: '{count} ficam na categoria «{category}».',
      },
      leaves: {
        one: '1 movimento deixa esta regra.',
        other: '{count} movimentos deixam esta regra.',
      },
      decidedExamples: 'Movimentos que esta regra decide',
      released: 'Os movimentos que deixarem de corresponder voltam a ser avaliados pelas outras regras.',
      heldBack: {
        one: '1 não muda, porque uma regra mais antiga já o decide:',
        other: '{count} não mudam, porque uma regra mais antiga já os decide:',
      },
      olderRule: {
        one: '«{text}» → {category}: 1 movimento',
        other: '«{text}» → {category}: {count} movimentos',
      },
      priority: 'Uma regra mais antiga tem sempre prioridade.',
      examples: 'Movimentos que mudam',
      times: { one: '1 movimento', other: '{count} movimentos' },
      more: { one: 'E mais 1.', other: 'E mais {count}.' },
      later: 'Vai aplicar-se aos próximos movimentos que importar.',
      tooShort: 'Escreva pelo menos 3 caracteres para ver que movimentos mudam.',
      noLetters: 'Escreva letras ou algarismos para ver que movimentos mudam.',
      failed: 'Não foi possível ver que movimentos mudam.',
    },
    created: {
      changed: {
        one: 'Regra {rule} criada. 1 movimento foi alterado.',
        other: 'Regra {rule} criada. {count} movimentos foram alterados.',
      },
      nothingYet: 'Regra {rule} guardada. Vai aplicar-se aos próximos movimentos que importar.',
      nothingChanged: 'Regra {rule} guardada. Nenhum movimento mudou.',
      earlier: 'Regra criada antes: {rule}.',
      heldBack: {
        one: '1 movimento que corresponde não foi alterado, porque a regra mais antiga «{text}» → {category} já o decide.',
        other:
          '{count} movimentos que correspondem não foram alterados, porque a regra mais antiga «{text}» → {category} já os decide.',
      },
      advice: {
        one: 'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esse movimento, corrija-o na lista.',
        other:
          'Uma regra mais antiga tem sempre prioridade. Se quiser mudar esses movimentos, corrija-os um a um na lista.',
      },
      older: 'Ou altere ou elimine a regra mais antiga na {rules}.',
      /** When the rule began with a group, and no list of movements is in sight. */
      adviceOfGroup: {
        one: 'Uma regra mais antiga tem sempre prioridade.',
        other: 'Uma regra mais antiga tem sempre prioridade.',
      },
      olderOfGroup: 'Para que a nova regra se aplique, altere ou elimine a mais antiga na {rules}.',
      olderLink: 'lista de regras',
      undo: 'Anular regra',
      undoing: 'A anular…',
      undoFailed: 'Não foi possível anular a regra. Tente de novo.',
      undone: {
        one: 'Regra {rule} anulada. 1 movimento foi alterado.',
        other: 'Regra {rule} anulada. {count} movimentos foram alterados.',
      },
      undoneNothing: 'Regra {rule} anulada. Nenhum movimento foi alterado.',
      corrected:
        'O movimento que corrigiu, «{description}», mantém a categoria que escolheu, «{category}». Se também estava errada, devolva-o a «{uncategorized}».',
      withoutCategory: 'O movimento que corrigiu, «{description}», está em «{category}».',
      giveBack: 'Devolver o movimento',
      givingBack: 'A devolver…',
      givenBack: 'O movimento «{description}» voltou a «{category}».',
      notGivenBack: 'Não foi possível devolver o movimento. Tente de novo.',
    },
  },
  categories: {
    title: 'Categorias',
    lede: 'Cada movimento fica numa categoria, e o tipo da categoria diz como ele conta nos totais. Para juntar duas, elimine uma e escolha a outra para receber os movimentos.',
    create: 'Nova categoria',
    /** The tables, one for each kind. */
    headings: {
      spending: 'Despesas',
      income: 'Receitas',
      internal_transfer: 'Transferências internas',
      uncategorized: 'Por categorizar',
    },
    kinds: {
      spending: 'Despesa',
      income: 'Receita',
      internal_transfer: 'Transferência interna',
      uncategorized: 'Por categorizar (conta como receita ou despesa conforme o sinal)',
    },
    list: {
      count: { one: '1 categoria', other: '{count} categorias' },
      none: 'Não há categorias deste tipo.',
      name: 'Nome',
      kind: 'Tipo',
      fixed: 'Compromisso fixo',
      fixedHint: 'Somado à parte no relatório',
      /** After the words of the column, for a screen reader. */
      ofCategory: 'de «{name}»',
      transactions: 'N.º de movimentos',
      unit: { one: 'movimento', other: 'movimentos' },
      actions: 'Ações',
      rename: 'Mudar o nome',
      renameOf: 'Mudar o nome da categoria «{name}»',
      changeKind: 'Mudar o tipo',
      changeKindOf: 'Mudar o tipo da categoria «{name}»',
      delete: 'Eliminar',
      deleteOf: 'Eliminar a categoria «{name}»',
      protected:
        'Esta categoria não pode ser eliminada nem mudar de tipo, porque recebe os movimentos que nenhuma regra reconhece.',
    },
    form: {
      title: 'Nova categoria',
      name: 'Nome da categoria',
      nameHint: 'por exemplo, "Animais de estimação"',
      kind: 'Tipo',
      kindHint:
        'Uma transferência interna é dinheiro entre as suas contas: não conta como receita nem como despesa.',
      fixed: 'Compromisso fixo',
      fixedHint: 'Uma despesa que se repete, como a renda, a luz ou uma prestação. O relatório soma estas despesas à parte.',
      submit: 'Criar categoria',
      submitting: 'A criar…',
      nameMissing: 'Indique um nome para a categoria.',
      nameTooLong: 'O nome da categoria pode ter até 60 caracteres.',
      nameTaken: 'Já existe uma categoria com esse nome.',
      failed: 'Não foi possível criar a categoria. Tente de novo.',
      done: 'Categoria «{name}» criada.',
      next: 'Já a pode escolher em {transactions} e em {rules}.',
      goOn: 'Continuar com os movimentos por categorizar',
    },
    rename: {
      submit: 'Guardar',
      submitting: 'A guardar…',
      failed: 'Não foi possível mudar o nome. Tente de novo.',
      done: 'A categoria «{before}» chama-se agora «{name}».',
    },
    fixed: {
      failed: 'Não foi possível guardar o compromisso fixo de «{name}». Tente de novo.',
      on: '«{name}» é agora um compromisso fixo.',
      off: '«{name}» já não é um compromisso fixo.',
    },
    kindChange: {
      title: 'Mudar o tipo da categoria «{name}»',
      question: 'Mudar o tipo da categoria «{name}» de {from} para {to}?',
      choose: 'Novo tipo',
      notChosen: 'Escolha o novo tipo para ver o que muda.',
      counting: 'A contar os movimentos…',
      notCounted: 'Não foi possível contar os movimentos desta categoria.',
      counts: {
        one: '1 movimento passa a contar de forma diferente nos totais e relatórios.',
        other: '{count} movimentos passam a contar de forma diferente nos totais e relatórios.',
      },
      countsNone: 'Não tem movimentos: os totais e os relatórios ficam iguais.',
      stays: 'Os movimentos e as regras ficam nesta categoria.',
      markLost: 'A marca «Compromisso fixo» será removida.',
      submit: 'Mudar tipo',
      submitting: 'A mudar…',
      failed: 'Não foi possível mudar o tipo. Tente de novo.',
      done: 'Tipo alterado.',
      where: 'A categoria «{name}» está agora em «{heading}».',
    },
    deletion: {
      title: 'Eliminar a categoria «{name}»?',
      counting: 'A contar os movimentos e as regras…',
      notCounted: 'Não foi possível contar os movimentos e as regras desta categoria.',
      /** The two halves of `both`. */
      moves: { one: 'Será movido 1 movimento', other: 'Serão movidos {count} movimentos' },
      removes: { one: 'eliminada 1 regra', other: 'eliminadas {count} regras' },
      both: '{moves} e {removes} da categoria «{name}».',
      /** The rules go with the movements to the receiving category. */
      together: 'Serão movidos {movements} e {rules} da categoria «{name}».',
      movements: { one: '1 movimento', other: '{count} movimentos' },
      ofRules: { one: '1 regra', other: '{count} regras' },
      onlyRulesMove: {
        one: 'Será movida 1 regra da categoria «{name}». Não tem movimentos.',
        other: 'Serão movidas {count} regras da categoria «{name}». Não tem movimentos.',
      },
      onlyMoves: '{moves} da categoria «{name}». Não tem regras.',
      onlyRemoves: {
        one: 'Será eliminada 1 regra da categoria «{name}». Não tem movimentos.',
        other: 'Serão eliminadas {count} regras da categoria «{name}». Não tem movimentos.',
      },
      nothing: 'A categoria «{name}» não tem movimentos nem regras.',
      receiver: 'Mover os movimentos para',
      receiverOfRules: 'Passar as regras para',
      receiverGone: 'Essa categoria já não existe. Escolha outra.',
      /** What changes in the totals when the receiving category counts in another way. */
      countsAs: {
        spending: 'Passam a contar como despesa nos totais e relatórios.',
        income: 'Passam a contar como receita nos totais e relatórios.',
        internal_transfer: 'Deixam de contar nos totais e relatórios.',
        uncategorized: 'Passam a contar nos totais e relatórios, como receita ou despesa conforme o sinal.',
      },
      uncategorized: 'Ficam todos por categorizar, também os que escolheu à mão, até os corrigir ou criar uma regra para eles.',
      whichRules: 'O que acontece às regras',
      rulesMove: { one: 'Passa para «{receiver}»', other: 'Passam para «{receiver}»' },
      rulesGo: { one: 'É eliminada', other: 'São eliminadas' },
      rules: { one: 'Regra que é eliminada', other: 'Regras que são eliminadas' },
      rulesMoving: { one: 'Regra que passa para «{receiver}»', other: 'Regras que passam para «{receiver}»' },
      rulesGoOn: {
        one: 'Continua a categorizar os próximos movimentos, agora em «{receiver}».',
        other: 'Continuam a categorizar os próximos movimentos, agora em «{receiver}».',
      },
      keepRules: {
        one: 'Sem ela, os próximos movimentos com esse texto podem ficar por categorizar. Para a manter, mude-lhe primeiro a categoria em {rules}.',
        other:
          'Sem elas, os próximos movimentos com esses textos podem ficar por categorizar. Para manter alguma, mude-lhe primeiro a categoria em {rules}.',
      },
      cardCountsTwice: {
        spending:
          'Se é aqui que estão os pagamentos do cartão, as compras do cartão e o pagamento da fatura passam a contar os dois como despesa: o mesmo dinheiro conta duas vezes.',
        income:
          'Se é aqui que estão os pagamentos do cartão, as compras do cartão e o pagamento da fatura passam a contar os dois nos totais: o mesmo dinheiro conta duas vezes.',
      },
      cardPayments:
        'Se é aqui que estão os pagamentos do cartão, a aplicação deixa também de avisar quando faltam as compras que eles pagaram.',
      final: 'Não é possível desfazer a eliminação.',
      submit: 'Eliminar categoria',
      submitting: 'A eliminar…',
      failed: 'Não foi possível eliminar a categoria. Tente de novo.',
      done: 'Categoria eliminada. {moved}, {removed}.',
      moved: { one: '1 movimento movido', other: '{count} movimentos movidos' },
      movedNone: 'Nenhum movimento movido',
      removed: { one: '1 regra eliminada', other: '{count} regras eliminadas' },
      removedNone: 'nenhuma regra eliminada',
      movedRules: { one: '1 regra movida', other: '{count} regras movidas' },
      doneNothing: 'Categoria eliminada. Não tinha movimentos nem regras.',
      where: 'Os movimentos de «{name}» estão agora em «{receiver}».',
      whereAll: 'Os movimentos e as regras de «{name}» estão agora em «{receiver}».',
      whereRules: 'As regras de «{name}» estão agora em «{receiver}».',
      see: 'Ver os movimentos de «{receiver}»',
    },
    gone: 'Esta categoria já não existe.',
  },
  pages: {
    label: 'Páginas',
    previous: 'Anterior',
    next: 'Seguinte',
    position: 'Página {page} de {pages}',
  },
  accounts: {
    title: 'Contas',
    lede: 'Uma conta por cada extrato do banco: a conta à ordem e cada cartão de crédito.',
    create: 'Nova conta',
    import: 'Importar ficheiro',
    name: 'Nome',
    type: 'Tipo',
    transactions: 'N.º de movimentos',
    mapping: 'Mapeamento guardado',
    mappingHint: 'Importa sem escolher as colunas',
    yes: 'Sim',
    no: 'Não',
    noTransactions: {
      title: 'Ainda não há movimentos.',
      text: 'Importe o extrato que descarregou do seu banco para ver para onde vai o dinheiro.',
    },
    types: {
      checking: 'Conta à ordem',
      credit_card: 'Cartão de crédito',
    },
    form: {
      title: 'Nova conta',
      name: 'Nome da conta',
      nameHint: {
        checking: 'por exemplo, "Conta à ordem CGD"',
        credit_card: 'por exemplo, "Cartão CGD"',
      },
      type: 'Tipo de conta',
      typeHint: 'O extrato do cartão de crédito fica numa conta só dele, separada da conta à ordem.',
      submit: 'Criar conta',
      submitting: 'A criar…',
      nameMissing: 'Indique um nome para a conta.',
      nameTooLong: 'O nome da conta pode ter até 80 caracteres.',
      nameTaken: 'Já existe uma conta com esse nome.',
    },
    created: 'Conta «{name}» criada.',
    next: {
      checking: 'Importe agora o extrato desta conta.',
      credit_card:
        'Importe agora o extrato deste cartão. As compras contam como despesas; o pagamento do cartão não conta outra vez.',
    },
    actions: 'Ações',
    delete: 'Eliminar conta',
    deleteOf: 'Eliminar conta «{name}»',
    deletion: {
      title: 'Eliminar a conta «{name}»?',
      removes: {
        one: 'Será removido 1 movimento, com as suas importações e o mapeamento guardado.',
        other: 'Serão removidos {count} movimentos, as suas importações e o mapeamento guardado.',
      },
      removesNone: 'Não tem movimentos. As importações e o mapeamento guardado, se existirem, também são removidos.',
      counting: 'A contar os movimentos desta conta…',
      notCounted: 'Não foi possível contar os movimentos desta conta.',
      keeps: 'As regras ficam. As categorias que escolheu à mão nesses movimentos perdem-se.',
      final: 'Não é possível desfazer a eliminação.',
      submit: 'Eliminar conta',
      submitting: 'A eliminar…',
      failed: 'Não foi possível eliminar a conta. Tente de novo.',
      done: {
        one: 'Conta eliminada. 1 movimento removido.',
        other: 'Conta eliminada. {count} movimentos removidos.',
      },
      doneNothing: 'Conta eliminada. Não tinha movimentos.',
    },
    gone: 'Esta conta já não existe.',
  },
  import: {
    title: 'Importar',
    file: {
      heading: '1. Ficheiro',
      account: 'Conta',
      accountHint: 'A conta a que este extrato pertence.',
      chooseAccount: 'Escolha a conta',
      accountMissing: 'Escolha uma conta.',
      accountGone: 'Esta conta já não existe. Escolha outra.',
      field: 'Ficheiro de extrato (CSV ou Excel)',
      hint: 'Exporte os movimentos no site do seu banco, em formato CSV ou Excel.',
      missing: 'Escolha um ficheiro.',
      changed: 'O ficheiro foi alterado ou já não está no mesmo sítio. Escolha-o de novo.',
      submit: 'Continuar',
      submitting: 'A ler…',
    },
    columns: {
      heading: '2. Colunas',
      recognised: 'Reconhecemos as colunas deste ficheiro. Confirme ou altere antes de importar.',
      unknown: 'Indique as colunas do ficheiro.',
      layoutChanged:
        'O formato do ficheiro mudou em relação ao último que importou nesta conta. Indique de novo as colunas.',
      remapping: 'Escolha de novo as colunas. Ao importar, esta escolha substitui a que estava guardada.',
      otherDate:
        'Na última importação desta conta, a data veio da coluna «{column}». Com outra coluna, movimentos que já importou podem entrar outra vez.',
      sign: {
        label: 'Neste ficheiro, os valores positivos são despesas',
        proposed:
          'Neste ficheiro a maioria dos valores é positiva: vão ser lidos como despesas. Confirme na pré-visualização.',
        question: 'Neste ficheiro, os valores positivos são',
        why: 'Este ficheiro não mostra se os valores positivos são compras ou dinheiro recebido. Procure em baixo, nas primeiras linhas do ficheiro, uma compra que conheça: se o valor dela não tem sinal menos, escolha «Despesas».',
        spending: 'Despesas',
        received: 'Dinheiro recebido',
        missing: 'Para importar, escolha primeiro o que são os valores positivos.',
        likeChecking:
          'Neste ficheiro a maioria dos valores é negativa, como num extrato da conta à ordem. Confirme que é mesmo o extrato de «{account}»; se não for, troque a conta em «1. Ficheiro», em cima.',
        otherColumn:
          'Escolheu outra coluna do montante. Indique outra vez se, nela, os valores positivos são despesas.',
        otherThanBefore: {
          spending:
            'Na última importação desta conta, os valores positivos eram dinheiro recebido. Neste ficheiro parecem ser despesas. Confirme na pré-visualização.',
          received:
            'Na última importação desta conta, os valores positivos eram despesas. Neste ficheiro parecem ser dinheiro recebido. Confirme na pré-visualização.',
        },
      },
      ignored: {
        one: 'A tabela começa na linha {row}. 1 linha fora da tabela (dados da conta e rodapé) foi ignorada e não é guardada.',
        other:
          'A tabela começa na linha {row}. {count} linhas fora da tabela (dados da conta e rodapé) foram ignoradas e não são guardadas.',
      },
      header: {
        wrong: 'O cabeçalho não está certo?',
        label: 'Linha de cabeçalho',
        hint: 'Escolha a linha que tem os nomes das colunas. Os algarismos aparecem como «•» e o que está acima dessa linha não é importado.',
        line: 'Linha {row}:',
        none: 'Não há outra linha deste ficheiro que possa ser o cabeçalho. Se os nomes das colunas não estão no ficheiro, acrescente-os por cima do primeiro movimento, por exemplo Data;Descrição;Montante, e escolha-o de novo.',
        reading: 'A ler o ficheiro com esta linha…',
        changed: 'O cabeçalho é agora a linha {row}.',
      },
      amountMode: {
        label: 'Como estão os montantes neste ficheiro',
        signed: 'Uma coluna de montante',
        debit_credit: 'Colunas separadas de débito e crédito',
      },
      date: 'Coluna da data',
      description: 'Coluna da descrição',
      amount: 'Coluna do montante',
      debit: 'Coluna de débito',
      credit: 'Coluna de crédito',
      choose: 'Escolha a coluna',
      raw: 'Primeiras linhas do ficheiro',
      unnamed: 'Sem coluna',
      reading: 'Como vai ser lido',
      sides: 'Nestas linhas: {out} e {in}.',
      out: { one: '1 saída', other: '{count} saídas' },
      in: { one: '1 entrada', other: '{count} entradas' },
      leftOut: '{reason}: a linha {row} não vai ser importada.',
      /** When no line of the file can be read: why, by the most common reason. */
      nothingReadable: {
        title: 'Nenhuma linha pôde ser lida com estas colunas.',
        date_unreadable: 'As datas têm de estar como 05-03-2026, 05/03/2026 ou 2026-03-05.',
        amount_unreadable:
          'Os montantes têm de estar como 1.234,56 ou 1234.56. Se as colunas do ficheiro estão separadas por vírgulas e os cêntimos também, guarde-o em Excel ou com ponto e vírgula.',
        description_missing: 'A coluna da descrição está vazia.',
        debit_and_credit_both_filled:
          'As linhas têm valor no débito e no crédito ao mesmo tempo. Verifique se escolheu as duas colunas certas.',
      },
      /** Rows of the whole file, also those that are not among the first ones shown. */
      willBeLeftOut: {
        one: '1 linha não vai ser importada.',
        other: '{count} linhas não vão ser importadas.',
        see: 'Ver quais e porquê',
        first: 'Aqui estão as primeiras {count}.',
        caption: 'Linhas que não vão ser importadas',
      },
      /** A workbook with movements in more than one sheet. */
      sheets: {
        title: 'Só foi lida a folha «{sheet}».',
        unread: {
          one: 'O ficheiro tem mais 1 folha com conteúdo, que não vai ser importada.',
          other: 'O ficheiro tem mais {count} folhas com conteúdo, que não vão ser importadas.',
        },
        wayOut: {
          one: 'Se também tiver movimentos, ponha-a em primeiro lugar no Excel e guarde, ou guarde-a em formato CSV, e importe esse ficheiro.',
          other:
            'Se também tiverem movimentos, importe-as uma de cada vez: no Excel, ponha a folha em primeiro lugar e guarde, ou guarde-a em formato CSV, e importe esse ficheiro.',
        },
      },
      pending: {
        one: 'Para importar, leia primeiro o aviso e confirme.',
        other: 'Para importar, leia primeiro os {count} avisos e confirme cada um.',
      },
      submit: 'Importar',
      submitting: 'A importar…',
    },
    moneyIn: {
      title: 'A maioria destes movimentos vai entrar como dinheiro recebido.',
      card: {
        box: 'Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito» com «Neste ficheiro, os valores positivos são despesas» escolhido: sem isso, as compras seriam contadas como receitas.',
        choice:
          'Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito» com «Despesas» escolhido em «Neste ficheiro, os valores positivos são»: sem isso, as compras seriam contadas como receitas.',
        remembered:
          'Se for um extrato de cartão de crédito, importe-o numa conta do tipo «Cartão de crédito». Se já é essa a conta, o sinal guardado não serve para este ficheiro: prima «Mapear de novo», em baixo, e corrija-o. Sem isso, as compras seriam contadas como receitas.',
        columns:
          'Verifique se a coluna de débito é a do dinheiro que saiu e a de crédito a do dinheiro que entrou: trocadas, as despesas seriam contadas como receitas.',
        columnsRemembered:
          'Verifique se a coluna de débito é a do dinheiro que saiu e a de crédito a do dinheiro que entrou. Se estão trocadas, prima «Mapear de novo», em baixo, e corrija-as: sem isso, as despesas seriam contadas como receitas.',
      },
      debits: 'Não importe se escolheu só a coluna dos débitos: as despesas seriam contadas como receitas.',
      right: 'Confirme só se for mesmo dinheiro que entrou nesta conta, como um ordenado. Se se enganar, pode eliminar a importação no Histórico.',
      confirm: 'Confirmo que são entradas de dinheiro nesta conta',
    },
    otherAccount: {
      title: 'As linhas deste ficheiro já estão na conta «{account}».',
      /** When only some of them are, and nothing stops her. */
      some: {
        one: '1 linha deste ficheiro já está na conta «{account}».',
        other: '{count} linhas deste ficheiro já estão na conta «{account}».',
      },
      rows: {
        one: '1 das {total} linhas entrou com o ficheiro «{file}», importado em {date}.',
        other: '{count} das {total} linhas entraram com o ficheiro «{file}», importado em {date}.',
      },
      /** They came with more than one import: the one with the most is named. */
      manyImports:
        '{found} das {total} linhas entraram com {imports} importações. A que trouxe mais, {rows}, foi a do ficheiro «{file}», importado em {date}.',
      wrongBefore:
        'Se este ficheiro é de «{chosen}», o engano foi nessa importação: elimine-a primeiro no Histórico e volte aqui para importar este ficheiro.',
      wrongManyBefore:
        'Se este ficheiro é de «{chosen}», o engano foi nessas {imports} importações: elimine-as primeiro no Histórico e volte aqui para importar este ficheiro.',
      history: 'Abrir o Histórico',
      wrongNow: 'Se este ficheiro é de «{account}», troque a conta em «1. Ficheiro», em cima.',
      twice: 'Se o importar aqui sem fazer nada disto, os mesmos movimentos ficam contados duas vezes.',
      /** When nothing has to be confirmed: a few rows can be equal by chance. */
      few: {
        only: 'Entrou com o ficheiro «{file}», importado em {date}.',
        chance: 'Se for coincidência, como a mesma comissão no mesmo dia, continue.',
        wrong:
          'Se forem os mesmos movimentos, ficariam contados duas vezes: elimine no Histórico a importação que estiver na conta errada, ou troque a conta em «1. Ficheiro», em cima.',
      },
      confirm: 'Confirmo que são movimentos diferentes e quero importá-los também nesta conta',
      opened: 'Já pode ver como o ficheiro vai ser lido.',
    },
    notRemembered: {
      column_without_name:
        'As colunas não ficam guardadas para a próxima vez, porque uma das que escolheu não tem nome no ficheiro. No próximo ficheiro desta conta, volta a escolhê-las.',
      column_name_repeated:
        'As colunas não ficam guardadas para a próxima vez, porque o ficheiro tem mais do que uma coluna com o mesmo nome. No próximo ficheiro desta conta, volta a escolhê-las.',
      column_name_like_data:
        'As colunas não ficam guardadas para a próxima vez, porque nenhuma tem um nome habitual num extrato ou porque o nome de uma delas parece um dado seu. No próximo ficheiro desta conta, volta a escolhê-las.',
    },
    remembered: {
      heading: '2. A usar o mapeamento guardado para esta conta',
      headerRow: 'Linha de cabeçalho',
      sign: 'Sinal',
      positive: 'Os valores positivos são despesas',
      negative: 'Os valores negativos são despesas',
      remap: 'Mapear de novo',
    },
    row: {
      date: 'Data',
      description: 'Descrição',
      amount: 'Montante',
      debit: 'Débito',
      credit: 'Crédito',
    },
    reasons: {
      date_unreadable: 'Data ilegível',
      amount_unreadable: 'Montante ilegível',
      description_missing: 'Descrição em falta',
      debit_and_credit_both_filled: 'Débito e crédito preenchidos na mesma linha',
    },
    result: {
      heading: '3. Resultado',
      imported: { one: '1 movimento importado.', other: '{count} movimentos importados.' },
      nothingNew: 'Nenhum movimento novo.',
      account: 'Conta:',
      file: 'Ficheiro:',
      skipped: {
        one: '1 movimento já existia nesta conta e não foi importado outra vez.',
        other: '{count} movimentos já existiam nesta conta e não foram importados outra vez.',
      },
      leftOut: { one: '1 linha não foi importada:', other: '{count} linhas não foram importadas:' },
      row: 'Linha',
      reason: 'Motivo',
      content: 'Conteúdo',
      showAll: 'Mostrar todas as linhas',
      transactions: 'Ver movimentos',
      again: 'Importar outro ficheiro',
    },
    problems: {
      file_too_large:
        'O ficheiro tem mais de 10 MB ou demasiadas linhas. Exporte um período mais curto no seu banco e tente de novo.',
      file_not_readable:
        'Não foi possível ler este ficheiro como CSV ou Excel. No seu banco, exporte os movimentos em formato CSV ou Excel e tente de novo.',
      /** After the one above, when it is neither. */
      openedByExcel:
        'Se o Excel abre este ficheiro, use «Guardar como», escolha «Livro do Excel (.xlsx)» e importe esse.',
      /** After a refusal of a file with the name of an Excel one, each in a line of its own. */
      password:
        'Se o ficheiro pede uma palavra-passe para abrir, retire-a primeiro: abra-o no Excel, apague a palavra-passe na proteção do livro e guarde. «Guardar como», só por si, mantém a palavra-passe.',
      firstSheet: 'Só é lida a primeira folha visível: os movimentos têm de estar nela.',
      header_missing:
        'Não encontrámos a linha com os nomes das colunas. Acrescente-a por cima do primeiro movimento, por exemplo Data;Descrição;Montante, e tente de novo.',
      debit_credit_columns:
        'Este ficheiro tem os débitos e os créditos em colunas separadas. Escolha «Colunas separadas de débito e crédito».',
      no_readable_rows:
        'Nenhuma linha pôde ser lida com estas colunas. Verifique a escolha das colunas.',
      mapping_invalid: 'Escolha três colunas diferentes.',
      four_columns: 'Escolha quatro colunas diferentes.',
      account_gone:
        'Esta conta já não existe: foi eliminada noutra janela. Escolha outra em «1. Ficheiro», em cima.',
    },
  },
  history: {
    title: 'Histórico de importações',
    lede: 'Cada ficheiro que importou, do mais recente para o mais antigo. Se importou um por engano, pode eliminar a importação: saem só os movimentos que entraram com ela.',
    heading: 'Importações',
    count: { one: '1 importação', other: '{count} importações' },
    empty: 'Ainda não importou nenhum ficheiro.',
    import: 'Importar ficheiro',
    when: 'Data e hora',
    file: 'Ficheiro',
    account: 'Conta',
    added: 'Adicionados',
    addedHint: 'Novos',
    skipped: 'Ignorados',
    skippedHint: 'Já existiam',
    rejected: 'Rejeitados',
    rejectedHint: 'Ilegíveis',
    actions: 'Ações',
    delete: 'Eliminar',
    deleteOf: 'Eliminar a importação do ficheiro «{file}», de {when}',
    deletion: {
      title: 'Eliminar a importação do ficheiro «{file}» na conta «{account}»?',
      removes: { one: 'Será removido 1 movimento.', other: 'Serão removidos {count} movimentos.' },
      removesNone: 'Não há movimentos para remover.',
      keeps: 'As regras ficam. As categorias que escolheu à mão nesses movimentos perdem-se.',
      again: 'Se outro ficheiro tiver os mesmos movimentos, importe-o outra vez para os recuperar.',
      submit: 'Eliminar importação',
      submitting: 'A eliminar…',
      failed: 'Não foi possível eliminar a importação. Tente de novo.',
      done: {
        one: 'Importação eliminada. 1 movimento removido.',
        other: 'Importação eliminada. {count} movimentos removidos.',
      },
      doneNothing: 'Importação eliminada. Não tinha movimentos.',
    },
    gone: 'Esta importação já não existe.',
  },
  settings: {
    title: 'Definições',
    location: {
      heading: 'Onde estão os seus dados',
      folder: 'Pasta dos dados',
      backup:
        'Os seus dados ficam apenas neste computador, nesta pasta. Para fazer uma cópia de segurança, copie esta pasta com a aplicação fechada.',
      noSync:
        'Não guarde esta pasta num serviço de sincronização (por exemplo, uma pasta partilhada na nuvem).',
      readable: 'Esta pasta pode ser lida por outras contas deste computador.',
    },
    deletion: {
      heading: 'Eliminar todos os dados',
      goes: 'O que é removido',
      going: [
        'Contas',
        'Movimentos',
        'Histórico de importações',
        'Mapeamentos guardados',
        'As categorias e regras que criou ou alterou',
      ],
      stays: 'O que fica',
      staying: [
        'As categorias e regras iniciais',
        'Os ficheiros do seu banco e as cópias que tenha guardado',
      ],
      copyFirst:
        'Não é possível desfazer a eliminação. Se quiser guardar uma cópia, faça-a primeiro: feche a aplicação e copie a pasta indicada em cima.',
      /** What has to be typed, letter by letter. */
      word: 'ELIMINAR',
      confirm: 'Para confirmar, escreva ELIMINAR',
      confirmHint: 'Em maiúsculas, sem espaços.',
      /** For who does not see the button change. */
      ready: 'Já pode eliminar todos os dados.',
      submit: 'Eliminar todos os dados',
      submitting: 'A eliminar…',
      failed: 'Não foi possível eliminar todos os dados. Tente de novo.',
      done: 'Todos os dados foram eliminados.',
      otherPages:
        'Se tiver outras páginas do programa abertas, feche-as: podem ainda mostrar o que foi eliminado.',
    },
  },
  openFromStart: {
    title: 'Abra a aplicação a partir do programa.',
    hint: 'Abra o Classificador-Bancario com duplo clique. Se ele já estiver aberto, abre-se uma página nova. O endereço completo também está na janela do programa e muda em cada arranque.',
  },
  notResponding: {
    title: 'A aplicação deixou de responder.',
    openAgain:
      'Abra o Classificador-Bancario outra vez: abre-se uma página nova. Esta já não volta a funcionar: pode fechá-la.',
    importing:
      'Se estava a importar um ficheiro, confirme se os movimentos já entraram antes de o importar outra vez.',
  },
} as const;
