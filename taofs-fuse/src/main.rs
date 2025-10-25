// TaoFS FUSE Mount - Utilitário para montar o TaoFS como filesystem

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use taofs_core::TaoFs;
use taofs_fuse::mount_taofs;
use tracing::{info, error};
use tracing_subscriber;

#[derive(Parser, Debug)]
#[command(name = "taofs-mount")]
#[command(about = "Monta um filesystem TaoFS via FUSE", long_about = None)]
struct Args {
    /// Caminho do filesystem TaoFS
    #[arg(value_name = "FILESYSTEM")]
    filesystem: PathBuf,
    
    /// Ponto de montagem
    #[arg(value_name = "MOUNTPOINT")]
    mountpoint: PathBuf,
    
    /// Modo verbose (mostra logs detalhados)
    #[arg(short, long)]
    verbose: bool,
    
    /// Modo debug (mostra todos os logs)
    #[arg(short, long)]
    debug: bool,
    
    /// Permitir acesso de outros usuários
    #[arg(long)]
    allow_other: bool,
    
    /// Montar em modo somente leitura
    #[arg(long)]
    readonly: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    
    // Configurar logging
    let log_level = if args.debug {
        tracing::Level::DEBUG
    } else if args.verbose {
        tracing::Level::INFO
    } else {
        tracing::Level::WARN
    };
    
    tracing_subscriber::fmt()
        .with_max_level(log_level)
        .with_target(false)
        .init();
    
    info!("TaoFS FUSE Mount v{}", env!("CARGO_PKG_VERSION"));
    info!("Filesystem: {:?}", args.filesystem);
    info!("Mountpoint: {:?}", args.mountpoint);
    
    // Verificar se o filesystem existe
    if !args.filesystem.exists() {
        error!("Filesystem não encontrado: {:?}", args.filesystem);
        anyhow::bail!("Filesystem não existe");
    }
    
    // Verificar se o ponto de montagem existe
    if !args.mountpoint.exists() {
        info!("Criando ponto de montagem: {:?}", args.mountpoint);
        std::fs::create_dir_all(&args.mountpoint)
            .context("Falha ao criar ponto de montagem")?;
    }
    
    // Abrir o filesystem TaoFS
    info!("Abrindo filesystem TaoFS...");
    let mut fs = TaoFs::open(&args.filesystem).await
        .context("Falha ao abrir filesystem TaoFS")?;
    
    // Criar ou carregar inode raiz
    info!("Carregando inode raiz...");
    let root_inode = fs.create_root_inode()
        .context("Falha ao criar inode raiz")?;
    
    let root_uuid = root_inode.id;
    
    info!("UUID raiz: {}", root_uuid);
    info!("Montando filesystem via FUSE...");
    
    // Montar via FUSE
    mount_taofs(fs, root_uuid, &args.mountpoint, root_inode)
        .context("Falha ao montar filesystem")?;
    
    info!("Filesystem desmontado com sucesso");
    Ok(())
}
