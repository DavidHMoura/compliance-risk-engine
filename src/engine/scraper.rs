use anyhow::{Context, Result};
use headless_chrome::{Browser, LaunchOptions};
use headless_chrome::protocol::cdp::Page::AddScriptToEvaluateOnNewDocument;
use std::path::Path;
use std::time::Duration;
use tracing::{info, warn};

const TARGET_URL: &str = "https://solucoes.receita.fazenda.gov.br/Servicos/certidaointernet/PJ/Emitir";

pub fn run_extraction_cycle(target_tax_id: &str) -> Result<bool> {
    info!("Initiating Headless Extraction for Tax ID: {}", target_tax_id);

    let user_agent = std::ffi::OsStr::new("--user-agent=Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/122.0.0.0 Safari/537.36");
    let automation_mask = std::ffi::OsStr::new("--disable-blink-features=AutomationControlled");

    let launch_options = LaunchOptions::default_builder()
        .headless(false)
        .sandbox(false)
        .window_size(Some((1920, 1080)))
        .args(vec![user_agent, automation_mask])
        .build()
        .context("Failed to build browser launch options")?;

    let browser = Browser::new(launch_options)
        .context("Failed to launch headless browser")?;

    let tab = browser.new_tab().context("Failed to open new tab")?;

    info!("Engaging WAF Bypass (Electronic Warfare Mode)...");

    let stealth_script = "
        Object.defineProperty(navigator, 'webdriver', { get: () => undefined });
        window.chrome = { runtime: {} };
        Object.defineProperty(navigator, 'languages', { get: () => ['pt-BR', 'pt', 'en-US', 'en'] });
        Object.defineProperty(navigator, 'plugins', { get: () => [1, 2, 3] });
    ".to_string();

    tab.call_method(AddScriptToEvaluateOnNewDocument {
        source: stealth_script,
        world_name: None,
        include_command_line_api: None,
        run_immediately: None,
    }).context("Failed to inject stealth payload via CDP")?;

    info!("Stealth payload injected. Navigating to target portal...");
    
    tab.navigate_to(TARGET_URL).context("Failed to navigate to target URL")?;
    
    info!("Waiting for initial network idle...");
    std::thread::sleep(Duration::from_secs(10));

    info!("Capturing visual evidence of landing page...");
    let png_data = tab.capture_screenshot(
        headless_chrome::protocol::cdp::Page::CaptureScreenshotFormatOption::Png,
        None,
        None,
        true,
    ).context("Failed to capture screenshot")?;

    let filename = format!("audit_evidence_{}.png", target_tax_id);
    std::fs::write(Path::new(&filename), png_data)
        .context("Failed to save audit evidence to disk")?;
    info!("Evidence secured at: {}", filename);

    info!("Searching for Tax ID input field [NI]...");
    
    let input_field = tab.wait_for_element("input[id='NI']")
        .context("Failed to locate Tax ID input field. Check the .png for WAF/404 screens.")?;

    input_field.type_into(target_tax_id)
        .context("Failed to inject Tax ID payload")?;

    info!("Tax ID injected successfully. Extraction cycle finished.");
    Ok(true)
}