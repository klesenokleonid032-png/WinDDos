use rand::seq::SliceRandom;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// Константы
const SAVE_FILE: &str = "save.json";
const CASINO_MIN_BALANCE: i64 = 1;
const SLOTS_MIN_BALANCE: i64 = 5;
const POLICE_FINE_BAL: i64 = 35;
const SELL_COMMISSION: f64 = 0.70;
const PRICE_UPDATE_INTERVAL: u64 = 4;
const NEWS_UPDATE_INTERVAL: u64 = 2;
const AUTO_SAVE_INTERVAL: u64 = 7;

#[derive(Serialize, Deserialize, Clone, Debug)]
struct GameState {
    current_news_text: String,
    gpu_level: i64,
    upgrade_cost_gpu: i64,
    bal: i64,
    btc: f64,
    price_btc: i64,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            current_news_text: String::new(),
            gpu_level: 1,
            upgrade_cost_gpu: 10,
            bal: 10,
            btc: 0.0,
            price_btc: 20,
        }
    }
}

impl GameState {
    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(SAVE_FILE, json);
        }
    }

    fn load() -> Self {
        match fs::read_to_string(SAVE_FILE) {
            Ok(content) => match serde_json::from_str::<GameState>(&content) {
                Ok(state) => {
                    println!("save load");
                    sleep_sec(0.5);
                    state
                }
                Err(_) => {
                    println!("save corrupted, using defaults");
                    sleep_sec(0.5);
                    Self::default()
                }
            },
            Err(_) => {
                println!("save not found, using defaults");
                sleep_sec(0.5);
                Self::default()
            }
        }
    }
}

// --- Системные утилиты ---

fn sleep_sec(secs: f64) {
    thread::sleep(Duration::from_secs_f64(secs));
}

fn clear() {
    if cfg!(target_os = "windows") {
        let _ = Command::new("cmd").args(["/C", "cls"]).status();
    } else {
        let _ = Command::new("clear").status();
    }
}

fn title_window(text: &str) {
    if cfg!(target_os = "windows") {
        let _ = Command::new("cmd")
            .args(["/C", &format!("title {}", text)])
            .status();
    }
}

fn color_mode(code: &str) {
    if cfg!(target_os = "windows") {
        let _ = Command::new("cmd")
            .args(["/C", &format!("color {}", code)])
            .status();
    }
}

fn read_input(prompt: &str) -> String {
    print!("{}", prompt);
    let _ = io::stdout().flush();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap_or(0);
    input.trim().to_string()
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

// --- Фоновые потоки ---

fn spawn_workers(state: Arc<Mutex<GameState>>) {
    // Поток изменения цены BTC
    let state_btc = Arc::clone(&state);
    thread::spawn(move || {
        let mut rng = rand::thread_rng();
        loop {
            sleep_sec(PRICE_UPDATE_INTERVAL as f64);
            if let Ok(mut s) = state_btc.lock() {
                let step = rng.gen_range(-1..=1);
                s.price_btc = (s.price_btc + step).max(1);
            }
        }
    });

    // Поток новостей
    let state_news = Arc::clone(&state);
    thread::spawn(move || {
        let mut rng = rand::thread_rng();
        let standard_news = [
            "Сегодня РКН заблокировал российский мессенджер MAX",
            "О великий def, без тебя нам будет плохо...",
            "Система WinDDoS работает стабильно.",
        ];
        loop {
            let choice = rng.gen_range(1..=20);
            if let Ok(mut s) = state_news.lock() {
                match choice {
                    1 => {
                        s.current_news_text =
                            "[DDos-K] - Стоимость ДДос-коина выросла на 5 баллов!".to_string();
                        s.price_btc += 5;
                    }
                    2 => {
                        s.current_news_text =
                            "[DDos-K] - Произошла массовая атака майнерами, ДДос-коин упал в цене на 5 баллов"
                                .to_string();
                        s.price_btc = (s.price_btc - 5).max(1);
                    }
                    _ => {
                        if let Some(news) = standard_news.choose(&mut rng) {
                            s.current_news_text = news.to_string();
                        }
                    }
                }
            }
            sleep_sec(NEWS_UPDATE_INTERVAL as f64);
        }
    });

    // Поток автосохранения
    let state_save = Arc::clone(&state);
    thread::spawn(move || loop {
        sleep_sec(AUTO_SAVE_INTERVAL as f64);
        let snapshot = state_save.lock().ok().map(|s| s.clone());
        if let Some(data) = snapshot {
            data.save();
        }
    });
}

// --- Игровые режимы ---

fn classic_casino(state: &Arc<Mutex<GameState>>) {
    let current_bal = state.lock().unwrap().bal;
    if current_bal < CASINO_MIN_BALANCE {
        println!("Вам к сожалению нельзя.");
        sleep_sec(1.0);
        return;
    }

    let mut rng = rand::thread_rng();

    loop {
        clear();
        title_window("Winddos казино-классика");
        let bal = state.lock().unwrap().bal;
        println!("\nТекущее кол-во очков: {}", bal);

        let choice = read_input("Выберите действие: \n - начать игру \n - выход \n:");
        if choice == "2" {
            return;
        }
        if choice != "1" {
            continue;
        }

        let bet: i64 = match read_input("Какое кол-во ставки будет?:").parse()
        {
            Ok(v) if v > 0 && v <= bal => v,
            Ok(_) => {
                println!("Ставка должна быть от 1 до {}!", bal);
                sleep_sec(1.5);
                continue;
            }
            Err(_) => {
                println!(
                    "Ой... Произошла ошибочка...\n\
                     РУКИ НОГИ ПООТРЫВАЮ ЕСЛИ БУДЕТЕ ВВОДИТЬ НЕ ЧИСЛА ИЗ ДОСТУПНЫХ"
                );
                sleep_sec(1.5);
                continue;
            }
        };

        let guess: i32 = match read_input("Выберите 1 или 2 \n:").parse() {
            Ok(v @ (1 | 2)) => v,
            _ => {
                println!(
                    "Ой... Произошла ошибочка...\n\
                     РУКИ НОГИ ПООТРЫВАЮ ЕСЛИ БУДЕТЕ ВВОДИТЬ НЕ ЧИСЛА ИЗ ДОСТУПНЫХ"
                );
                sleep_sec(1.5);
                continue;
            }
        };

        let result = rng.gen_range(1..=2);
        let mut s = state.lock().unwrap();
        if result == guess {
            s.bal += bet * 2;
            println!(
                "Вы выиграли! Ставка умножена на бал к балансу.\nВаш баланс = {}",
                s.bal
            );
        } else {
            s.bal = (s.bal - bet).max(0);
            println!("Проигрыш, ставка отнимается от баланса.");
        }
        let new_bal = s.bal;
        drop(s);

        sleep_sec(2.0);
        if new_bal < CASINO_MIN_BALANCE {
            break;
        }
    }
}

fn slots_casino(state: &Arc<Mutex<GameState>>) {
    title_window("Winddos слоты");
    if state.lock().unwrap().bal < SLOTS_MIN_BALANCE {
        println!("Вам к сожалению нельзя, у вас менее 5 баллов");
        sleep_sec(2.0);
        return;
    }

    clear();
    println!("Добро пожаловать Сэр. У вас как раз есть 5 баллов для игры.\n");
    sleep_sec(2.0);

    let symbols = ["₸", "$", "₽"];
    let mut rng = rand::thread_rng();

    loop {
        clear();
        let choice = read_input("Будете играть?  or [] - начать играть, [q] - выйти. \n");
        if choice.eq_ignore_ascii_case("q") {
            break;
        }

        println!("Начинаю крутить барабаны \nЖдите...");
        sleep_sec(0.5);

        let s1 = symbols.choose(&mut rng).unwrap();
        let s2 = symbols.choose(&mut rng).unwrap();
        let s3 = symbols.choose(&mut rng).unwrap();
        println!("| {} | {} | {} |", s1, s2, s3);

        let mut s = state.lock().unwrap();
        if s1 == s2 && s2 == s3 {
            println!("Джекпот! Вы получили +7 баллов к балансу (старые 5 баллов не отнимались)");
            s.bal += 7;
        } else if s1 == s2 || s2 == s3 || s1 == s3 {
            println!("Не джекпот, но и не выигрыш, деньги не отнимаются");
        } else {
            println!("Не повезло. Отнимаю 5 баллов.");
            s.bal -= 5;
        }
        let remaining = s.bal;
        drop(s);

        sleep_sec(2.0);
        if remaining < SLOTS_MIN_BALANCE {
            println!("У вас закончились баллы, уходите.");
            sleep_sec(2.0);
            break;
        }
    }
}

fn btc_sell_buy(state: &Arc<Mutex<GameState>>) {
    loop {
        clear();
        let (bal, btc, price_btc) = {
            let s = state.lock().unwrap();
            (s.bal, s.btc, s.price_btc)
        };

        println!("--=== БАНК КРИПТОВАЛЮТ ===--");
        println!("Ваш баланс: {}", bal);
        println!("На вашем крипто-кошельке: {}", btc);
        println!(
            "Стоимость ДДос-коина (ОБНОВЛЯЕТСЯ РАЗ В 4 секунды): {}",
            price_btc
        );
        println!("{}", "-".repeat(25));
        println!("Управление: \n - Купить \n - Продать \n[q] - Выйти \n[Enter] - обновить цены");

        let action = read_input("user>>").to_lowercase();
        match action.as_str() {
            "q" => break,
            "1" => {
                let fix_price = state.lock().unwrap().price_btc;
                println!("\nЦена зафиксирована: {}", fix_price);
                if read_input("Вы уверены? -Да, -Нет: ") != "1" {
                    continue;
                }

                match read_input("Сколько купить?: ").parse::<i64>() {
                    Ok(qty) if qty > 0 => {
                        let total_cost = fix_price * qty;
                        let mut s = state.lock().unwrap();
                        if s.bal < total_cost {
                            println!("Недостаточно средств! Нужно {}", total_cost);
                        } else {
                            s.btc = round2(s.btc + qty as f64);
                            s.bal -= total_cost;
                            println!("Оплата прошла успешно!");
                        }
                        drop(s);
                        sleep_sec(2.0);
                    }
                    Ok(_) => {
                        println!("Число должно быть больше 0");
                        sleep_sec(1.0);
                    }
                    Err(_) => {
                        println!("Ошибка! Вводи только цифры.");
                        sleep_sec(1.0);
                    }
                }
            }
            "2" => {
                let fix_price = state.lock().unwrap().price_btc;
                let sell_price = (fix_price as f64) * SELL_COMMISSION;
                match read_input("Сколько ДДос-коинов вы хотите продать?:").parse::<f64>()
                {
                    Ok(sell_btc) if sell_btc > 0.0 => {
                        let current_btc = state.lock().unwrap().btc;
                        if current_btc >= sell_btc {
                            if read_input("Вы уверены?  - да,  - нет \n:") == "1" {
                                let profit = (sell_btc * sell_price) as i64;
                                let mut s = state.lock().unwrap();
                                s.btc = round2(s.btc - sell_btc);
                                s.bal += profit;
                                drop(s);
                                println!("Продано. С комиссией 30%");
                                sleep_sec(2.0);
                            }
                        } else {
                            println!("Недостаточно ДДос-коинов на балансе");
                            sleep_sec(2.0);
                        }
                    }
                    Ok(_) => {
                        println!("Вводите положительные числа.");
                        sleep_sec(2.0);
                    }
                    Err(_) => {
                        println!("Вводите именно число.");
                        sleep_sec(2.0);
                    }
                }
            }
            _ => {}
        }
    }
}
fn mining_wdd(state: &Arc<Mutex<GameState>>) {
    clear();
    title_window("Майнинг.wdd");
    println!("Подождите...");
    sleep_sec(0.5);
    println!("Компиляция...");
    sleep_sec(1.5);
    println!("Компиляция завершена, запуск...");
    let colors = [
        "32", "52", "03", "23", "42", "32", "52", "03", "23", "42", "32", "52", "03", "23", "42",
        "25",
    ];
    for c in colors {
        color_mode(c);
        sleep_sec(0.1);
    }
    clear();
    sleep_sec(0.7);
    color_mode("2");
    println!("Выберите действие: \n - Майнинг ДДос-коинов \n[q] - выйти");
    let mut rng = rand::thread_rng();
    loop {
        let choice = read_input("user/майнинг.wdd>>").to_lowercase();
        if choice == "q" {
            break;
        }
        if choice != "1" {
            continue;
        }
        let cycles: i64 = match read_input("Сколько циклов выполнить? \nuser/майнинг.wdd>>").parse()
        {
            Ok(v) if v > 0 => v,
            _ => {
                println!("Введите число!!!\n");
                continue;
            }
        };
        if rng.gen_range(1..=1000) <= 5 {
            println!("🚨🚨🚨🚨🚨");
            println!("ПОЛИЦИЯ НАСТИГЛА ВАС");
            println!("штраф -35 баллов, -все ддос-коины");
            let mut s = state.lock().unwrap();
            s.bal = (s.bal - POLICE_FINE_BAL).max(0);
            s.btc = 0.0;
            break;
        }
        let mut final_btc = 0.0;
        for i in 0..cycles {
            println!("Начало майнинга...");
            sleep_sec(2.0);
            let base_income: f64 = rng.gen_range(0.05..=0.2);
            let mut s = state.lock().unwrap();
            let rew = round2(base_income * (s.gpu_level as f64));
            s.btc = round2(s.btc + rew);
            final_btc = s.btc;
            drop(s);
            println!("Цикл {}/{} завершено. \nДобыто: {}", i + 1, cycles, rew);
        }
        println!(
            "Циклы были выполнены. Сумма ДДос-коинов на кошельке: {}\n",
            final_btc
        );
    }
}
fn service_mining(state: &Arc<Mutex<GameState>>) {
    loop {
        clear();
        title_window("Service WinDDos");
        color_mode("80");
        let (bal, cost, level) = {
            let s = state.lock().unwrap();
            (s.bal, s.upgrade_cost_gpu, s.gpu_level)
        };
        println!("Сервисный Центр WinDDos");
        println!("{}", "-".repeat(50));
        println!(
            "Баланс: {}, Стоимость улучшения: {}, Уровень видеокарты {}",
            bal, cost, level
        );
        println!(" - Улучшение видеокарты \n - выход");
        let choice = read_input(":");
        if choice == "2" {
            break;
        }
        if choice == "1" {
            let confirm =
                read_input("Уверены покупать улучшение? \n - Да \n - Нет (выходит из сервиса): ");
            if confirm == "1" {
                let mut s = state.lock().unwrap();
                if s.bal >= s.upgrade_cost_gpu {
                    println!("Покупка...");
                    s.bal -= s.upgrade_cost_gpu;
                    s.upgrade_cost_gpu = (s.upgrade_cost_gpu as f64 * 1.5) as i64;
                    s.gpu_level += 1;
                    println!(
                        "Оплачено, Уровень GPU: {}, Баланс: {} \nP.S. \n
Я добавлю в будущем улучшения времени майнинга.",
                        s.gpu_level, s.bal
                    );
                    drop(s);
                    sleep_sec(3.0);
                } else {
                    drop(s);
                    println!("Недостаточно баллов на балансе. \n(иди работай)");
                    sleep_sec(2.0);
                }
            } else if confirm == "2" {
                break;
            }
        }
    }
}
fn main() {
    let initial_state = GameState::load();
    let state = Arc::new(Mutex::new(initial_state));
    spawn_workers(Arc::clone(&state));
    loop {
        title_window("Winddos main");
        clear();
        color_mode("07");
        let (bal, btc, news) = {
            let s = state.lock().unwrap();
            (s.bal, s.btc, s.current_news_text.clone())
        };
        println!(
            "Mikrosoft Winddos [Version уйуйуйуйуй] \n
(c) Корпорация Майкрософт (Mikrosoft Korporation). Все права не защищены."
        );
        println!("{}", "-".repeat(37));
        println!("Ваш баланс равен = {}", bal);
        println!("Количество ДДос-коинов у вас = {}", btc);
        println!("{}", "-".repeat(37));
        println!("Новости:");
        println!("{}", news);
        println!("Обновление новостей происходит раз в 2 секунды (нажмите Enter чтобы обновить).");
        println!("{}", "-".repeat(37));
        let choice = read_input(
            "\n1 - классический казик\n
2 - слоты\n
3 - покупка криптовалют\n
4 - Майнинг\n
5 - Сервис улучшения майнинга\n
0 - Выйти из программы (ОБЯЗАТЕЛЬНО ДЛЯ СОХРАНЕНИЯ).\n\n:",
        );
        match choice.as_str() {
            "0" => {
                let snapshot = state.lock().unwrap().clone();
                snapshot.save();
                break;
            }
            "1" => classic_casino(&state),
            "2" => slots_casino(&state),
            "3" => btc_sell_buy(&state),
            "4" => mining_wdd(&state),
            "5" => service_mining(&state),
            _ => {}
        }
    }
}
