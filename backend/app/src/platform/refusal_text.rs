//! What the terminal says when the product does not start (SP-015, Behavior
//! 3): what happened, whether anything was changed, and what to do.
//!
//! The one place for these texts. They hold nothing of the store, no message
//! of a library and no token but the one of the instance already running.

use std::path::Path;

use super::logging::Cause;
use super::settings::Settings;
use super::{files, session};

/// The product was opened again and the page of the running one was opened.
pub const ALREADY_OPEN: &str =
    "O Classificador Bancário já está aberto. Abrimos a página no seu navegador.\n";

/// The one that is running is not this program.
pub const ANOTHER_VERSION: &str = "Está aberta outra versão do Classificador Bancário. Feche a \
     janela dela e abra este programa outra vez.\n";

/// The other instance has no address: it is stopping, or still starting.
pub const WAITING: &str = "Aguarde um momento…\n";

/// It did not finish in the time a stop takes.
pub const NOT_FINISHED: &str = "O Classificador Bancário ainda não acabou de abrir ou de fechar \
     noutra janela. Os seus dados não foram alterados. Espere um minuto e abra este programa \
     outra vez. Se voltar a acontecer, reinicie o computador.\n";

/// What to tell when asking for help, below the text that names it: the window
/// shows no line of the log.
pub fn code_line(cause: Cause, migration: Option<u32>) -> String {
    let code = cause.code();
    match migration {
        Some(version) => format!("Código: {code} (migração {version})\n"),
        None => format!("Código: {code}\n"),
    }
}

/// The text for the cause of a refused start. `settings` are those of the
/// start, or none when they are what was refused.
pub fn refusal_text(cause: Cause, settings: Option<&Settings>) -> String {
    let data_dir = settings.map(|settings| settings.data_dir.as_path());
    let with_folder = |text: &str| match data_dir {
        Some(folder) => format!("{text}\nPasta de dados: {}\n", folder.display()),
        None => format!("{text}\n"),
    };
    let alone = |text: &str| format!("{text}\n");
    // Without a `_`: a new cause does not compile before somebody decides.
    match cause {
        Cause::StoreUnavailable | Cause::StoreFailed | Cause::StoreConstraintFailed => with_folder(
            "O Classificador Bancário não conseguiu abrir os seus dados. O ficheiro pode estar \
             danificado ou a ser usado por outro programa, ou o disco pode estar cheio. O \
             ficheiro não foi apagado. Feche os outros programas, confirme que há espaço no \
             disco e tente de novo. Se continuar, mude o nome da pasta indicada em baixo, para a \
             guardar, e ponha no lugar dela a sua cópia de segurança da pasta, com o nome que ela \
             tinha.",
        ),
        Cause::StoreDamaged => with_folder(
            "Os seus dados estão danificados e a aplicação não os abriu. Nada foi alterado. \
             Mude o nome da pasta indicada em baixo, para a guardar, e ponha no lugar dela a sua \
             cópia de segurança da pasta, com o nome que ela tinha. Se não tem uma cópia, mude o \
             nome da pasta na mesma: a aplicação volta a abrir, sem dados.",
        ),
        Cause::JournalUncertain => with_folder(
            "A aplicação fechou a meio de uma gravação e não consegue saber se o que ficou por \
             acabar é destes dados. Não os abriu e nada foi alterado. Se acabou de instalar esta \
             versão e não mexeu na pasta, abra uma vez a versão anterior, que acaba a gravação, e \
             depois esta. Se não, mude o nome da pasta indicada em baixo, para a guardar, e ponha \
             no lugar dela a sua cópia de segurança da pasta, com o nome que ela tinha. Se não tem \
             uma cópia, não apague nada e peça ajuda, com o código abaixo.",
        ),
        Cause::MigrationFailed => alone(
            "Não foi possível atualizar os seus dados para esta versão. Ficaram como estavam \
             antes. Volte a usar a versão anterior da aplicação e comunique o problema, com o \
             código abaixo.",
        ),
        Cause::MigrationCopyFailed => with_folder(
            "Antes de atualizar os seus dados, a aplicação faz uma cópia deles, e não o \
             conseguiu. Nada foi alterado. Confirme que há espaço no disco e que pode escrever \
             na pasta de dados e tente de novo.",
        ),
        Cause::StoreNewerThanProgram => alone(
            "Os seus dados foram gravados por uma versão mais recente da aplicação. Nada foi \
             alterado. Use essa versão ou uma posterior.",
        ),
        Cause::DataFolderUnavailable | Cause::TokenFileUnavailable => with_folder(
            "Não foi possível usar a pasta de dados. Confirme que a pasta existe, que pode \
             escrever nela e que há espaço no disco e tente de novo.",
        ),
        Cause::PortUnavailable if settings.is_some_and(|settings| settings.port.is_some()) => {
            alone(
                "A porta definida em BANK_CLASSIFIER_PORT está a ser usada por outro programa. \
                 Retire essa definição, para que seja escolhida uma porta livre, ou indique \
                 outra.",
            )
        }
        Cause::PortUnavailable => {
            alone("Não foi possível obter uma porta livre neste computador. Tente de novo.")
        }
        Cause::ListenAddressNotLoopback => alone(
            "A definição BANK_CLASSIFIER_ADDRESS só aceita 127.0.0.1: a aplicação só pode ser \
             usada neste computador. Corrija-a ou retire-a.",
        ),
        Cause::SettingInvalid => alone(
            "Uma definição não é válida. BANK_CLASSIFIER_PORT tem de ser um número entre 1 e \
             65535 e BANK_CLASSIFIER_DATA_DIR um caminho completo. Corrija-as ou retire-as.",
        ),
        Cause::AlreadyRunning => already_running(data_dir),
        Cause::StartingDataInvalid
        | Cause::ServerFailed
        // These stop a request, or nothing at all, never a start.
        | Cause::HostNotAllowed
        | Cause::OriginNotAllowed
        | Cause::SessionRequired
        | Cause::BodyTooLarge
        | Cause::ContentTypeNotJson
        | Cause::NotFound
        | Cause::DataFolderReadableByOthers
        | Cause::StoreReadableByOthers
        | Cause::JournalNotNeeded
        | Cause::StopDeadlineReached
        | Cause::HandlerPanicked
        | Cause::BodyUnreadable
        | Cause::NameTaken
        | Cause::ValidationFailed
        | Cause::RuleTextTooShort
        | Cause::CategoryUnknown
        | Cause::CategoryProtected
        | Cause::FileTooLarge
        | Cause::ContentTypeNotMultipart
        | Cause::PartMissing
        | Cause::PartRepeated
        | Cause::TooManyParts
        | Cause::LayoutChanged
        | Cause::MappingRequired
        | Cause::MappingInvalid
        | Cause::DebitCreditColumns
        | Cause::FileEmpty
        | Cause::FileNotAWorkbook
        | Cause::FileIsMarkup
        | Cause::TooManyEntries
        | Cause::TooMuchContent
        | Cause::TooManyCells
        | Cause::WorkbookUnreadable
        | Cause::NoVisibleSheet
        | Cause::ReadingTooSlow
        | Cause::FileNotText
        | Cause::TooManyLines
        | Cause::TooManyFields
        | Cause::FieldTooLong
        | Cause::LineUnreadable
        | Cause::TableNotFound
        | Cause::HeaderMissing
        | Cause::NoDataRow
        | Cause::ReaderPanicked
        | Cause::NoReadableRows
        | Cause::SignRequired
        | Cause::FoundInOtherAccount
        | Cause::MoneyInUnconfirmed => alone(
            "Não foi possível iniciar a aplicação. Tente de novo; se continuar, comunique o \
             problema, com o código abaixo.",
        ),
    }
}

/// What a second start says when it opens no page. The address is shown only when both session
/// files are there and nobody else could have written them.
pub fn already_running(data_dir: Option<&Path>) -> String {
    const RUNNING: &str = "O Classificador Bancário já está a correr.";
    let address = data_dir
        .filter(|folder| matches!(files::open_to_others(folder), Ok(false)))
        .and_then(session::running_address);
    match address {
        Some(address) => format!("{RUNNING} Abra este endereço no navegador:\n{address}\n"),
        None => format!("{RUNNING}\n"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::platform::session::SessionFiles;
    use crate::platform::settings::StatementLimits;
    use crate::platform::token::StartupToken;

    fn settings(data_dir: &Path, port: Option<u16>) -> Settings {
        Settings {
            port,
            data_dir: data_dir.to_path_buf(),
            is_default_folder: false,
            statement_limits: StatementLimits::default(),
        }
    }

    // SP-015/TC-7
    #[test]
    fn sp015_tc7_every_cause_that_stops_a_start_is_explained() {
        let settings = settings(Path::new("/dados/da/pessoa"), None);
        const OPEN: &str = "O Classificador Bancário não conseguiu abrir os seus dados.";
        const FOLDER: &str = "Não foi possível usar a pasta de dados.";
        const OTHER: &str = "Não foi possível iniciar a aplicação.";
        for (cause, start, shows_folder) in [
            (Cause::StoreUnavailable, OPEN, true),
            (Cause::StoreFailed, OPEN, true),
            (Cause::StoreConstraintFailed, OPEN, true),
            (
                Cause::StoreDamaged,
                "Os seus dados estão danificados e a aplicação não os abriu. Nada foi alterado.",
                true,
            ),
            (
                Cause::JournalUncertain,
                "A aplicação fechou a meio de uma gravação e não consegue saber se o que ficou \
                 por acabar é destes dados. Não os abriu e nada foi alterado.",
                true,
            ),
            (
                Cause::MigrationFailed,
                "Não foi possível atualizar os seus dados para esta versão. Ficaram como \
                 estavam antes.",
                false,
            ),
            (
                Cause::MigrationCopyFailed,
                "Antes de atualizar os seus dados, a aplicação faz uma cópia deles",
                true,
            ),
            (
                Cause::StoreNewerThanProgram,
                "Os seus dados foram gravados por uma versão mais recente da aplicação. Nada \
                 foi alterado.",
                false,
            ),
            (Cause::DataFolderUnavailable, FOLDER, true),
            (Cause::TokenFileUnavailable, FOLDER, true),
            (
                Cause::ListenAddressNotLoopback,
                "A definição BANK_CLASSIFIER_ADDRESS só aceita 127.0.0.1",
                false,
            ),
            (
                Cause::SettingInvalid,
                "Uma definição não é válida. BANK_CLASSIFIER_PORT",
                false,
            ),
            (Cause::StartingDataInvalid, OTHER, false),
            (Cause::ServerFailed, OTHER, false),
        ] {
            let text = refusal_text(cause, Some(&settings));
            assert!(text.starts_with(start), "{cause:?}: {text}");
            let folder = "\nPasta de dados: /dados/da/pessoa\n";
            assert_eq!(text.ends_with(folder), shows_folder, "{cause:?}");
            assert_eq!(text.contains("/dados"), shows_folder, "{cause:?}");
            assert!(text.ends_with('\n') && !text.contains("  "), "{cause:?}");
        }
    }

    // SP-015/TC-7
    #[test]
    fn sp015_tc7_a_taken_port_is_explained_by_whether_it_was_set() {
        let folder = Path::new("/dados");
        let of = |port| refusal_text(Cause::PortUnavailable, Some(&settings(folder, port)));
        assert!(of(Some(4321)).starts_with("A porta definida em BANK_CLASSIFIER_PORT"));
        assert!(of(None).starts_with("Não foi possível obter uma porta livre"));
    }

    // SP-017/TC-3
    #[test]
    fn sp017_tc3_the_texts_name_the_code_that_is_shown_below_them() {
        assert_eq!(
            code_line(Cause::MigrationFailed, Some(2)),
            "Código: migration_failed (migração 2)\n"
        );
        assert_eq!(
            code_line(Cause::ServerFailed, None),
            "Código: server_failed\n"
        );
        let settings = settings(Path::new("/dados"), None);
        for cause in [Cause::MigrationFailed, Cause::ServerFailed] {
            let text = refusal_text(cause, Some(&settings));
            assert!(text.ends_with("com o código abaixo.\n"), "{text}");
        }
    }

    #[test]
    fn a_second_start_shows_the_address_of_the_running_instance() {
        let folder = tempfile::tempdir().unwrap();
        let text = || {
            let settings = settings(folder.path(), None);
            refusal_text(Cause::AlreadyRunning, Some(&settings))
        };
        #[cfg(unix)]
        let set_mode = |mode| {
            use std::os::unix::fs::PermissionsExt;
            let permissions = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(folder.path(), permissions).unwrap();
        };
        #[cfg(unix)]
        set_mode(0o700);
        let only_the_sentence = "O Classificador Bancário já está a correr.\n";
        assert_eq!(text(), only_the_sentence);

        let token = StartupToken::generate();
        let _files = SessionFiles::write(folder.path(), 4321, token.clone()).unwrap();
        assert_eq!(
            text(),
            format!(
                "O Classificador Bancário já está a correr. Abra este endereço no navegador:\n\
                 http://127.0.0.1:4321/#token={}\n",
                token.expose()
            )
        );

        #[cfg(unix)]
        for mode in [0o704, 0o702, 0o740, 0o720] {
            set_mode(mode);
            assert_eq!(text(), only_the_sentence);
        }
    }
}
