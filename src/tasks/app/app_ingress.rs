use crate::args::GlobalArguments;
use crate::helpers::cmd::cmd_completion::wait_for_cmd_completion;
use crate::helpers::engine::app_engine;
use crate::helpers::output::{OutputArgs, render_result};
use crate::helpers::validation::is_hostname;
use crate::task_common::error::{
    IngressNotDeclaredSnafu, IngressRuleInvalidSnafu, IngressTargetMissingSnafu, TaskError,
};
use gallium_api_client::apis::{applications_api, ingresses_api};
use ipnetwork::Ipv4Network;
use serde_json::{Value, json};
use snafu::OptionExt;

const LETS_ENCRYPT_CLIENT: &str = "LETS_ENCRYPT_DEFAULT";

#[derive(clap::Args)]
pub(crate) struct SetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Name of the ingress in the AppSpec
    ingress: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    rule: RuleArguments,
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(clap::Args, Default)]
struct RuleArguments {
    /// Hostname to serve. Required for an HTTP ingress
    #[arg(long)]
    hostname: Option<String>,
    /// How to serve TLS. Required for an HTTP ingress
    #[arg(long, value_enum, value_name = "MODE")]
    tls: Option<TlsMode>,
    /// Let's Encrypt account email. Required with --tls acme
    #[arg(long, value_name = "EMAIL")]
    acme_email: Option<String>,
    /// TCP or UDP host port to listen on [default: the container port]
    #[arg(long, value_name = "PORT")]
    listen_port: Option<u16>,
    /// IPv4 network to accept connections from. Can be repeated.
    #[arg(long, value_name = "CIDR")]
    ip_allow: Vec<Ipv4Network>,
}

#[derive(clap::ValueEnum, Clone, Copy)]
enum TlsMode {
    /// Serve a certificate from Let's Encrypt
    Acme,
    /// Serve a self-signed certificate
    SelfSigned,
    /// Serve plain HTTP
    Disabled,
}

#[derive(clap::Args)]
pub(crate) struct UnsetArguments {
    /// Name of the app
    #[arg(value_name = "APP_NAME")]
    name: String,
    /// Name of the ingress in the AppSpec
    ingress: String,
    /// Slug of the container engine
    #[arg(long, value_name = "SLUG")]
    engine: Option<String>,
    #[command(flatten)]
    output: OutputArgs,
}

struct Target {
    port_type: String,
    port: u64,
}

pub(crate) async fn set(
    global_args: &GlobalArguments,
    args: SetArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let engine_param = crate::api::path_param(&engine)?;
    let name = crate::api::path_param(&args.name)?;
    let ingress = crate::api::path_param(&args.ingress)?;

    let app = applications_api::get_application(api_client.config(), engine_param, name).await?;
    let spec = app.spec.unwrap_or_default();
    let declaration = spec
        .pointer("/ingresses")
        .and_then(|ingresses| ingresses.get(ingress))
        .context(IngressNotDeclaredSnafu { name, ingress })?;
    let target = target(&spec, declaration).context(IngressTargetMissingSnafu { name, ingress })?;
    let rule = rule(&args.rule, ingress, &target)
        .map_err(|reason| IngressRuleInvalidSnafu { reason }.build())?;

    let response =
        ingresses_api::set_ingress(api_client.config(), engine_param, name, ingress, Some(rule))
            .await?;
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("{engine}/{name}: ingress '{ingress}' set"),
        &args.output,
    )
}

pub(crate) async fn unset(
    global_args: &GlobalArguments,
    args: UnsetArguments,
) -> Result<(), TaskError> {
    let api_client = global_args.build_authed_api_client().await?;
    let engine = app_engine(
        &api_client,
        args.engine.as_deref(),
        &args.name,
        &args.output,
    )
    .await?;
    let engine_param = crate::api::path_param(&engine)?;
    let name = crate::api::path_param(&args.name)?;
    let ingress = crate::api::path_param(&args.ingress)?;

    let app = applications_api::get_application(api_client.config(), engine_param, name).await?;
    let configured = app
        .configuration
        .ingresses
        .get(ingress)
        .context(IngressNotDeclaredSnafu { name, ingress })?;
    if !configured.set {
        return render_result(
            &Value::Null,
            &format!("{engine}/{name}: ingress '{ingress}' has no rule"),
            &args.output,
        );
    }

    let response =
        ingresses_api::remove_ingress(api_client.config(), engine_param, name, ingress).await?;
    wait_for_cmd_completion(&api_client, &response.command_id).await?;
    render_result(
        &response,
        &format!("{engine}/{name}: ingress '{ingress}' unset"),
        &args.output,
    )
}

fn target(spec: &Value, declaration: &Value) -> Option<Target> {
    let container = declaration.get("container")?.as_str()?;
    let port = declaration.get("port")?.as_str()?;
    let port = spec
        .get("containers")?
        .get(container)?
        .get("ports")?
        .get(port)?;
    Some(Target {
        port_type: port.get("type")?.as_str()?.to_string(),
        port: port.get("port")?.as_u64()?,
    })
}

fn rule(args: &RuleArguments, ingress: &str, target: &Target) -> Result<Value, String> {
    let port_type = target.port_type.as_str();
    let requires = |option: &str| {
        format!("Ingress {ingress} targets an {port_type} port, so {option} is required")
    };
    let excludes = |option: &str| {
        let article = if port_type == "HTTP" { "an" } else { "a" };
        format!("Ingress {ingress} targets {article} {port_type} port, so {option} does not apply")
    };

    let mut rule = match port_type {
        "HTTP" => {
            if args.listen_port.is_some() {
                return Err(excludes("--listen-port"));
            }
            let hostname = args
                .hostname
                .as_deref()
                .ok_or_else(|| requires("--hostname"))?;
            if !is_hostname(hostname) {
                return Err(format!(
                    "{hostname} is not a hostname of at least two lowercase labels, such as wiki.example.com"
                ));
            }
            let mut rule = json!({ "protocol": "HTTP", "hostname": hostname });
            match (args.tls.ok_or_else(|| requires("--tls"))?, &args.acme_email) {
                (TlsMode::Acme, Some(email)) => {
                    rule["tlsMode"] = json!("acme");
                    rule["acmeClient"] = json!(LETS_ENCRYPT_CLIENT);
                    rule["letsEncryptAccountEmail"] = json!(email);
                }
                (TlsMode::Acme, None) => return Err("--tls acme requires --acme-email".to_string()),
                (_, Some(_)) => {
                    return Err("--acme-email applies only with --tls acme".to_string());
                }
                (TlsMode::SelfSigned, None) => rule["tlsMode"] = json!("selfSigned"),
                (TlsMode::Disabled, None) => rule["tlsMode"] = json!("disabled"),
            }
            rule
        }
        "TCP" | "UDP" => {
            for (given, option) in [
                (args.hostname.is_some(), "--hostname"),
                (args.tls.is_some(), "--tls"),
                (args.acme_email.is_some(), "--acme-email"),
            ] {
                if given {
                    return Err(excludes(option));
                }
            }
            let listen_port = args.listen_port.map_or(target.port, u64::from);
            json!({ "protocol": port_type, "listenPort": listen_port })
        }
        other => {
            return Err(format!(
                "Ingress {ingress} targets a port of type {other}, which this version of the CLI does not know"
            ));
        }
    };
    rule["listenSource"] = json!("host");
    if !args.ip_allow.is_empty() {
        let networks: Vec<String> = args.ip_allow.iter().map(Ipv4Network::to_string).collect();
        rule["access"] = json!({ "ipAllowList": networks });
    }
    Ok(rule)
}
