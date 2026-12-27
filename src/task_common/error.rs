use crate::api::errors::ApiClientError;
use crate::helpers::helper_cmd_error::HelperCommandError;
use snafu::prelude::*;
use std::path::PathBuf;

#[derive(Debug, Snafu)]
#[snafu(visibility(pub))]
pub enum TaskError {
    #[snafu(display("Configuration error: {description}"))]
    Configuration { description: String },

    #[snafu(display("I/O error working with configuration file"))]
    ConfigIo { source: std::io::Error },

    #[snafu(display("Configuration serialization/deserialization error"))]
    ConfigSerde { source: serde_json::Error },

    #[snafu(display("I/O error working with credentials file"))]
    CredentialsIo { source: std::io::Error },

    #[snafu(display("Credentials serialization/deserialization error"))]
    CredentialsSerde { source: serde_json::Error },

    #[snafu(display(
        "Failed to use system keychain. Use `{} login --credential-store file` to store credentials in a file",
        crate::helpers::cli::exe_display_name()
    ))]
    Keychain { source: keyring::Error },

    #[snafu(display("Failed to read input for {field}"))]
    UserInputInvalid {
        field: &'static str,
        source: dialoguer::Error,
    },

    #[snafu(display("Integer overflow computing {field}"))]
    IntegerOverflow {
        field: &'static str,
        source: std::num::TryFromIntError,
    },

    #[snafu(display("Value '{val}' for {field} invalid: {reason}"))]
    UserInputInvalidValueReason {
        val: String,
        field: &'static str,
        reason: &'static str,
    },

    #[snafu(display("Invalid state: {reason}"))]
    InvalidState { reason: &'static str },

    #[snafu(display("Required parameter missing: {reason}"))]
    RequiredParameterMissing { reason: &'static str },

    #[snafu(display("Invalid state for {command}: {reason}"))]
    InvalidStateForCommand {
        command: &'static str,
        reason: String,
    },

    #[snafu(display("Requested operation not supported ({op}): {reason}"))]
    RequestedOperationNotSupported { op: &'static str, reason: String },

    #[snafu(display("API Client Error"), context(false))]
    ApiClientError { source: ApiClientError },

    #[snafu(display(
        "Not logged in. Run `{} login` first.",
        crate::helpers::cli::exe_display_name()
    ))]
    NotLoggedIn,

    #[snafu(display(
        "No active org. Run `{} org use <slug>` or pass --org. Known orgs: {}",
        crate::helpers::cli::exe_display_name(),
        known_orgs.join(", ")
    ))]
    NoActiveOrg { known_orgs: Vec<String> },

    #[snafu(display("Unknown org {org_slug}. Known orgs: {}", known_orgs.join(", ")))]
    UnknownOrg {
        org_slug: String,
        known_orgs: Vec<String>,
    },

    #[snafu(display("API Response missing expected field: {field}"))]
    ApiResponseMissingField { field: &'static str },

    #[snafu(display("Command {slug} failed: {cmd_type}"))]
    CommandFailure { slug: String, cmd_type: String },

    #[snafu(display("App {name} not found"))]
    AppNotFound { name: String },

    #[snafu(display("App {name} has no running AppSpec because it has not been deployed"))]
    AppNotDeployed { name: String },

    #[snafu(display("App {name} does not declare secret input {key}"))]
    SecretNotDeclared { name: String, key: String },

    #[snafu(display("App {name} does not declare file {key}"))]
    FileNotDeclared { name: String, key: String },

    #[snafu(display("File is too large (max size 1 MiB)"))]
    FileTooLarge,

    #[snafu(display(
        "Give the value with --from-file or --from-stdin when there is no terminal or the output is JSON"
    ))]
    SecretValueRequired,

    #[snafu(display("Username required"))]
    UsernameRequired,

    #[snafu(display("{registry} is not a valid registry hostname (e.g. docker.io, ghcr.io)"))]
    RegistryInvalid { registry: String },

    #[snafu(display("The engine returned an encryption key that cannot be used: {reason}"))]
    EncryptionKeyInvalid { reason: String },

    #[snafu(display("Could not encrypt the value"))]
    Encryption { source: age::EncryptError },

    #[snafu(display("App {name} does not declare ingress {ingress}"))]
    IngressNotDeclared { name: String, ingress: String },

    #[snafu(display("Ingress {ingress} of app {name} targets an undeclared port"))]
    IngressTargetMissing { name: String, ingress: String },

    #[snafu(display("{reason}"))]
    IngressRuleInvalid { reason: String },

    #[snafu(display("Input {key} is given more than once"))]
    DuplicateInput { key: String },

    #[snafu(display("App {name} is ambiguous. Pass --engine {engines}"))]
    AppNameAmbiguous { name: String, engines: String },

    #[snafu(display(
        "Engine must be specified explicitly when working with machine-readable output"
    ))]
    MustSpecifyEngine,

    #[snafu(display("{} is not a valid AppSpec", path.display()))]
    AppSpecInvalid { path: PathBuf },

    #[snafu(display(
        "Command {slug} has the status {status}, which this version of the CLI does not know"
    ))]
    CommandStatusUnknown { slug: String, status: String },

    #[snafu(display("Confirmation declined"))]
    ConfirmationDeclined,

    #[snafu(display("Confirmation required to perform destructive action (pass --yes)"))]
    ConfirmationRequired,

    #[snafu(display("Command {slug} failed: {reason}"))]
    CommandFailedWithReason { slug: String, reason: String },

    #[snafu(display("Command {slug} did not finish within {seconds} seconds"))]
    CommandTimedOut { slug: String, seconds: u64 },

    #[snafu(display("Command response for {cmd_type} missing or invalid"))]
    CommandResponseMissingOrInvalid {
        cmd_type: String,
        serde_err: Option<serde_json::Error>,
    },

    #[snafu(display("Helper command error"))]
    HelperCommand { source: HelperCommandError },

    #[snafu(display("Filesystem error ({op}) at {}", path.display()))]
    Filesystem {
        op: &'static str,
        path: PathBuf,
        source: std::io::Error,
    },

    #[snafu(display("Couldn't initialize connection to container"))]
    ExecConnect {
        #[snafu(source(from(tokio_tungstenite::tungstenite::Error, Box::new)))]
        source: Box<tokio_tungstenite::tungstenite::Error>,
    },

    #[snafu(display("Container session lost"))]
    ExecSession {
        #[snafu(source(from(tokio_tungstenite::tungstenite::Error, Box::new)))]
        source: Box<tokio_tungstenite::tungstenite::Error>,
    },

    #[snafu(display("{message}"))]
    ExecFailed { message: String },

    #[snafu(display("IO error writing command output"))]
    ExecOutput { source: std::io::Error },

    #[snafu(display("Could not change terminal mode"))]
    Terminal { source: std::io::Error },

    #[snafu(display("Could not read standard input"))]
    Stdin { source: std::io::Error },

    #[snafu(display("Task '{task}' panicked"))]
    TaskPanicked {
        task: &'static str,
        source: tokio::task::JoinError,
    },

    #[snafu(display("Failed to initialize {name}"))]
    Initialize {
        name: &'static str,
        source: Box<dyn std::error::Error + Send + Sync>,
    },

    #[snafu(whatever, display("{message}"))]
    UnhandledError {
        message: String,
        #[snafu(source(from(Box<dyn std::error::Error + Send + Sync>, Some)))]
        source: Option<Box<dyn std::error::Error + Send + Sync>>,
    },
}
