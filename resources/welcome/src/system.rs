// Leitura de estado do sistema — somente leitura, sempre.
//
// Regra do contrato: abrir a janela NUNCA eleva privilégio. Tudo aqui é
// subprocesso de consulta (`lspci -k`, `dkms status`, `fwupdmgr get-devices`)
// rodando como o usuário. As poucas ações que precisam de root (instalador,
// atualização de firmware) só disparam depois de um clique e via pkexec.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Limite duro por comando: um `lspci` travado não pode congelar a UI.
const TIMEOUT: Duration = Duration::from_secs(12);

#[derive(Debug, Clone, Default)]
pub struct OsRelease {
    pub pretty: String,
    pub name: String,
    pub version_id: String,
    pub codename: String,
    pub id_like: String,
    pub home_url: String,
}

impl OsRelease {
    /// Lê o os-release de `path` ou dos locais padrão. Devolve None se nada
    /// existir — a UI mostra um texto de reserva em vez de quebrar.
    pub fn load(path: Option<&str>) -> Option<OsRelease> {
        let mut candidates: Vec<String> = Vec::new();
        if let Some(p) = path {
            candidates.push(p.to_string());
        } else {
            candidates.push("/usr/lib/os-release".into());
            candidates.push("/etc/os-release".into());
        }

        for file in candidates {
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let mut o = OsRelease::default();
            for line in text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let Some((k, v)) = line.split_once('=') else {
                    continue;
                };
                let v = v.trim().trim_matches('"').trim_matches('\'').to_string();
                match k {
                    "PRETTY_NAME" => o.pretty = v,
                    "NAME" => o.name = v,
                    "VERSION_ID" => o.version_id = v,
                    "VERSION_CODENAME" => o.codename = v,
                    "ID_LIKE" => o.id_like = v,
                    "HOME_URL" => o.home_url = v,
                    _ => {}
                }
            }
            if o.pretty.is_empty() {
                o.pretty = if o.name.is_empty() {
                    "Roseus Linux".into()
                } else {
                    o.name.clone()
                };
            }
            return Some(o);
        }
        None
    }

    pub fn version_line(&self) -> String {
        match (self.version_id.is_empty(), self.codename.is_empty()) {
            (false, false) => format!("{} · {}", self.version_id, self.codename),
            (false, true) => self.version_id.clone(),
            (true, false) => self.codename.clone(),
            (true, true) => "Roseus Linux".into(),
        }
    }

    pub fn is_roseus(&self) -> bool {
        self.pretty.to_lowercase().contains("roseus") || self.id_like.contains("roseus")
    }
}

/// Resultado de um comando de diagnóstico.
#[derive(Debug, Clone)]
pub struct Probe {
    pub cmd: String,
    pub stdout: String,
    pub stderr: String,
    pub code: Option<i32>,
    pub missing: bool,
    pub timed_out: bool,
}

impl Probe {
    pub fn ok(&self) -> bool {
        !self.missing && !self.timed_out && self.code == Some(0)
    }

    /// Texto único para exibir no bloco de diagnóstico.
    pub fn render(&self) -> String {
        if self.missing {
            return format!(
                "$ {}\n(não instalado neste sistema — comando ausente no PATH)",
                self.cmd
            );
        }
        if self.timed_out {
            return format!(
                "$ {}\n(tempo esgotado após {}s; nada foi executado como root)",
                self.cmd,
                TIMEOUT.as_secs()
            );
        }
        let mut out = format!("$ {}\n", self.cmd);
        let body = if self.stdout.trim().is_empty() {
            self.stderr.trim()
        } else {
            self.stdout.trim()
        };
        if body.is_empty() {
            out.push_str("(sem saída)");
        } else {
            out.push_str(body);
        }
        match self.code {
            Some(0) => {}
            Some(c) => out.push_str(&format!("\n\n(código de saída {c})")),
            None => out.push_str("\n\n(interrompido)"),
        }
        out
    }
}

/// Roda um comando de leitura com timeout. Nunca usa shell: os argumentos vão
/// como vetor, então nada de interpolação de string vira execução acidental.
pub fn probe(argv: &[&str]) -> Probe {
    let cmd = argv.join(" ");
    let Some(prog) = argv.first() else {
        return Probe {
            cmd,
            stdout: String::new(),
            stderr: String::new(),
            code: None,
            missing: true,
            timed_out: false,
        };
    };

    // Resolve no PATH sem depender do shell; se não existir, nem tenta.
    if which(prog).is_none() {
        return Probe {
            cmd,
            stdout: String::new(),
            stderr: String::new(),
            code: None,
            missing: true,
            timed_out: false,
        };
    }

    let started = Instant::now();
    let mut child = match Command::new(prog)
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("LC_ALL", "C.UTF-8")
        .env("LANG", "C.UTF-8")
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return Probe {
                cmd,
                stdout: String::new(),
                stderr: format!("falha ao executar: {e}"),
                code: None,
                missing: false,
                timed_out: false,
            }
        }
    };

    // Espera com polling curto: std não tem wait_timeout. `try_wait` guarda o
    // status no Child, então o `wait_with_output` seguinte ainda lê os pipes.
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return match child.wait_with_output() {
                    Ok(out) => Probe {
                        cmd,
                        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
                        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
                        code: status.code(),
                        missing: false,
                        timed_out: false,
                    },
                    Err(e) => Probe {
                        cmd,
                        stdout: String::new(),
                        stderr: format!("falha ao ler a saída: {e}"),
                        code: status.code(),
                        missing: false,
                        timed_out: false,
                    },
                };
            }
            Ok(None) => {
                if started.elapsed() > TIMEOUT {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Probe {
                        cmd,
                        stdout: String::new(),
                        stderr: String::new(),
                        code: None,
                        missing: false,
                        timed_out: true,
                    };
                }
                std::thread::sleep(Duration::from_millis(120));
            }
            Err(e) => {
                let _ = child.kill();
                return Probe {
                    cmd,
                    stdout: String::new(),
                    stderr: format!("falha ao esperar o processo: {e}"),
                    code: None,
                    missing: false,
                    timed_out: false,
                };
            }
        }
    }
}

pub fn which(program: &str) -> Option<std::path::PathBuf> {
    if program.contains('/') {
        let p = std::path::PathBuf::from(program);
        return if p.is_file() {
            Some(p)
        } else {
            None
        };
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        let candidate = dir.join(program);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Coleta de drivers
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
pub struct DriverReport {
    /// Uma linha por placa de vídeo/rede encontrada, já formatada em pt-BR.
    pub devices: Vec<String>,
    pub pci: Probe,
    pub dkms: Probe,
    pub fwupd: Option<Probe>,
    pub nvidia: bool,
    pub fwupd_available: bool,
    /// Comandos de instalação sugeridos, mostrados ao usuário (nunca rodados).
    pub hints: Vec<String>,
}

pub fn driver_report() -> DriverReport {
    let pci = probe(&["lspci", "-k"]);
    let dkms = probe(&["dkms", "status"]);
    let fwupd = if which("fwupdmgr").is_some() {
        Some(probe(&["fwupdmgr", "get-devices", "--no-unreported-check"]))
    } else {
        None
    };

    let mut devices = Vec::new();
    let mut nvidia = false;
    let mut nvidia_proprietary_loaded = false;

    if pci.ok() {
        // Agrupa "00:02.0 VGA ..." com as linhas indentadas que seguem.
        let mut current: Option<(String, Vec<String>)> = None;
        let flush = |cur: &mut Option<(String, Vec<String>)>, out: &mut Vec<String>| {
            if let Some((head, tail)) = cur.take() {
                let lower = head.to_lowercase();
                let interesting = lower.contains("vga compatible")
                    || lower.contains("3d controller")
                    || lower.contains("display controller")
                    || lower.contains("ethernet")
                    || lower.contains("network controller")
                    || lower.contains("wireless");
                if interesting {
                    let driver = tail
                        .iter()
                        .find(|l| l.contains("Kernel driver in use:"))
                        .map(|l| l.split(':').nth(1).unwrap_or("").trim().to_string());
                    let line = match driver {
                        Some(d) => format!("{head}  →  driver: {d}"),
                        None => format!("{head}  →  sem driver carregado"),
                    };
                    out.push(line);
                }
            }
        };

        for line in pci.stdout.lines() {
            if line.starts_with(char::is_whitespace) {
                if let Some((_, tail)) = current.as_mut() {
                    tail.push(line.trim().to_string());
                }
            } else {
                flush(&mut current, &mut devices);
                let lower = line.to_lowercase();
                if lower.contains("nvidia") {
                    nvidia = true;
                }
                current = Some((line.trim().to_string(), Vec::new()));
            }
        }
        flush(&mut current, &mut devices);

        for line in pci.stdout.lines() {
            if line.contains("Kernel driver in use: nvidia") {
                nvidia_proprietary_loaded = true;
            }
        }
    }

    let dkms_lines: Vec<String> = if dkms.ok() {
        dkms.stdout
            .lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect()
    } else {
        Vec::new()
    };

    let fwupd_available = fwupd.as_ref().map(|p| p.ok()).unwrap_or(false);

    // O campo `nvidia` vai no relatório para a UI poder destacar a linha de
    // vídeo; o hint abaixo só existe quando o driver livre está no comando.
    let mut hints = Vec::new();
    if nvidia && !nvidia_proprietary_loaded {
        hints.push(
            "Placa NVIDIA detectada com o driver livre (nouveau). O driver proprietário \
             está em non-free e pode ser instalado com: \
             sudo apt install nvidia-driver firmware-misc-nonfree"
                .to_string(),
        );
    }
    if dkms_lines.is_empty() && !dkms.ok() {
        hints.push(
            "O comando `dkms` não respondeu: módulos de terceiros (NVIDIA, VirtualBox) \
             não estão instalados ou o pacote dkms não está presente."
                .to_string(),
        );
    }
    if fwupd_available {
        hints.push(
            "Atualizações de firmware são aplicadas pelo app 'Atualizações' (fwupd) ou por \
             `fwupdmgr update` no terminal — os dois pedem autorização na hora."
                .to_string(),
        );
    }

    DriverReport {
        devices,
        pci,
        dkms,
        fwupd,
        nvidia,
        fwupd_available,
        hints,
    }
}

/// Abre o instalador. É a única chamada do app que eleva privilégio, e só
/// acontece a partir de um clique no botão.
pub fn launch_installer() -> Result<(), String> {
    let mut cmd = if which("pkexec").is_some() {
        vec!["pkexec", "calamares"]
    } else {
        vec!["calamares"]
    };
    if which(cmd[0]).is_none() {
        return Err(format!(
            "{} não está instalado nesta imagem",
            cmd[0]
        ));
    }
    if cmd.len() > 1 && which(cmd[1]).is_none() {
        cmd = vec!["calamares"];
        if which("calamares").is_none() {
            return Err("o instalador Calamares não está instalado nesta imagem".into());
        }
    }
    spawn_detached(&cmd)
}

pub fn launch_program(argv: &[&str]) -> Result<(), String> {
    spawn_detached(argv)
}

fn spawn_detached(argv: &[&str]) -> Result<(), String> {
    let Some(prog) = argv.first() else {
        return Err("comando vazio".into());
    };
    Command::new(prog)
        .args(&argv[1..])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("não foi possível executar {prog}: {e}"))
}
