use tracing_appender::non_blocking;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{Layer, filter, fmt::layer};

/// Настройка логирования
pub fn setup_tracing() -> WorkerGuard {
    // Настройка логирования в файл
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("log")
        .filename_suffix("txt")
        .max_log_files(30)
        .build("logs")
        .expect("Ошибка при создании логгера в файл");

    // Настройка неблокирующей записи в файл
    let (non_blocking_file_appender, _guard) = non_blocking(file_appender);

    // Слой для лоигрования в файл
    let file_layer = layer()
        .with_ansi(false)
        .with_target(false)
        .with_writer(non_blocking_file_appender)
        .with_filter(filter::LevelFilter::INFO);

    // Слой для лоигрования в консоль
    let stdout_layer = layer()
        .with_target(false)
        .with_writer(std::io::stdout)
        .with_filter(filter::LevelFilter::INFO);

    tracing_subscriber::registry()
        .with(stdout_layer)
        .with(file_layer)
        .init();

    _guard
}
