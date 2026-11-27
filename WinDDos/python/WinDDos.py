import json
import os
import platform
import random
import threading
import time
import base64

# Глобальные переменные
current_news_text = ""
gpu_level = 1
upgrade_cost_gpu = 10
bal = 10
btc = 0
price_btc = 20

# Константы
CASINO_MIN_BALANCE = 1
SLOTS_MIN_BALANCE = 5
POLICE_FINE_BAL = 35
SELL_COMMISSION = 0.70
PRICE_UPDATE_INTERVAL = 4
NEWS_UPDATE_INTERVAL = 2
AUTO_SAVE_INTERVAL = 7


def clear():
    """Очищает экран консоли."""
    os.system("cls" if os.name == "nt" else "clear")


def title_window(text):
    """Устанавливает заголовок окна (только для Windows)."""
    if platform.system() == "Windows":
        os.system(f"title {text}")


def color_mode(code):
    """Устанавливает цвет консоли (только для Windows)."""
    if os.name == "nt":
        os.system(f"color {code}")


def save_game():
    """Сохраняет текущее состояние игры в файл save.json."""
    data = {
        "current_news_text": current_news_text,
        "gpu_level": gpu_level,
        "upgrade_cost_gpu": upgrade_cost_gpu,
        "bal": bal,
        "btc": btc,
        "price_btc": price_btc
    }
    with open("save.json", "w", encoding="utf-8") as f:
        json.dump(data, f, ensure_ascii=False)

def load_game():
    """Загружает состояние игры из файла save.json."""
    global btc, bal, price_btc, gpu_level, upgrade_cost_gpu, current_news_text

    try:
        with open("save.json", "r", encoding="utf-8") as f:
            data = json.load(f)

        current_news_text = data["current_news_text"]
        gpu_level = data["gpu_level"]
        upgrade_cost_gpu = data["upgrade_cost_gpu"]
        bal = data["bal"]
        btc = data["btc"]
        price_btc = data["price_btc"]
        print("save load")
        time.sleep(0.5)
    except FileNotFoundError:
        print("save not found, using defaults")
        time.sleep(0.5)


def course_btc():
    """Фоновый поток: случайное изменение цены BTC каждые 4 секунды."""
    global price_btc

    while True:
        step_price_btc = random.randint(-1, 1)
        price_btc += step_price_btc
        if price_btc < 1:
            price_btc = 1
        time.sleep(PRICE_UPDATE_INTERVAL)


def classic_casino():
    """Игра 'классическое казино' (угадай 1 или 2)."""
    global bal

    if bal < CASINO_MIN_BALANCE:
        print("Вам к сожалению нельзя.")
        time.sleep(1)
        return

    while True:
        clear()
        title_window("Winddos казино-классика")
        print()
        try:
            print("Текущее кол-во очков:", bal)
            casino_user_choice = input(
                "Выберите действие: \n[1] - начать игру \n[2] - выход \n:"
            )
            if casino_user_choice == "1":
                print("Текущее кол-во очков:", bal)
                bet = int(input("Какое кол-во ставки будет?:"))
                casino_choice = int(input("Выберите 1 или 2 \n:"))
                result = random.randint(1, 2)
                if result == casino_choice:
                    print("Вы выиграли! Ставка умножена на бал к балансу.")
                    bal += bet * 2
                    print(f"Ваш баланс = {bal}")
                    time.sleep(2)
                else:
                    print("Проигрыш, ставка отнимается от баланса.")
                    bal -= bet
                    time.sleep(2)
                    if bal < 0:
                        bal = 0
                        break
            elif casino_user_choice == "2":
                return
        except ValueError:
            print(
                "Ой... Произошла ошибочка...\n"
                "Пожалуйста, перезапустите режим 1.\n"
                "P.S\nРУКИ НОГИ ПООТРЫВАЮ ЕСЛИ БУДЕТЕ ВВОДИТЬ НЕ ЧИСЛА ИЗ ДОСТУПНЫХ"
            )
            time.sleep(1)


def slots_casino():
    """Игра 'слоты' (3 символа, ставка 5 баллов)."""
    global bal

    title_window("Winddos слоты")
    if bal < SLOTS_MIN_BALANCE:
        print("Вам к сожалению нельзя, у вас менее 5 баллов")
        time.sleep(2)
        return

    clear()
    print("Добро пожаловать Сэр. У вас как раз есть 5 баллов для игры.\n")
    time.sleep(2)

    while True:
        clear()
        slots_casino_choice = input(
            "Будете играть? [1] or [] - начать играть, [q] - выйти. \n"
        )
        if slots_casino_choice == "q":
            break

        print("Начинаю крутить барабаны \nЖдите...")
        time.sleep(0.5)
        symbols = ["₸", "$", "₽"]
        slot_1 = random.choice(symbols)
        slot_2 = random.choice(symbols)
        slot_3 = random.choice(symbols)
        print(f"| {slot_1} | {slot_2} | {slot_3} |")

        if slot_1 == slot_2 == slot_3:
            print("Джекпот! Вы получили +7 баллов к балансу (старые 5 баллов не отнимались)")
            bal += 7
            time.sleep(2)
        elif slot_1 == slot_2 or slot_2 == slot_3 or slot_1 == slot_3:
            print("Не джекпот, но и не выигрыш, деньги не отнимаются")
            time.sleep(2)
        else:
            print("Не повезло. Отнимаю 5 баллов.")
            bal -= 5
            if bal < SLOTS_MIN_BALANCE:
                print("У вас закончились баллы, уходите.")
                time.sleep(2)
                break


def btc_sell_buy():
    """Торговля криптовалютой (покупка/продажа с комиссией)."""
    global bal, btc

    while True:
        clear()
        print("--=== БАНК КРИПТОВАЛЮТ ===--")
        print(f"Ваш баланс: {bal}")
        print(f"На вашем крипто-кошельке: {btc}")
        print(f"Стоимость ДДос-коина (ОБНОВЛЯЕТСЯ РАЗ В 4 секунды): {price_btc}")
        print("-" * 25)
        print("Управление: \n[1] - Купить \n[2] - Продать \n[q] - Выйти \n[Enter] - обновить цены")
        crypto_bank = input("user>>")

        if crypto_bank == "1":
            fix_price = price_btc
            while True:
                try:
                    print(f"\nЦена зафиксирована: {fix_price}")
                    confirmation = input("Вы уверены? [1]-Да, [2]-Нет: ")
                    if confirmation == "1":
                        quantity_buy_btc = int(input("Сколько купить?: "))
                        if quantity_buy_btc <= 0:
                            print("Число должно быть больше 0")
                            continue
                        ok_price = fix_price * quantity_buy_btc
                        if bal < ok_price:
                            print(f"Недостаточно средств! Нужно {ok_price}")
                            time.sleep(2)
                            break
                        else:
                            btc += quantity_buy_btc
                            bal -= ok_price
                            print("Оплата прошла успешно!")
                            time.sleep(2)
                            break
                    else:
                        break
                except ValueError:
                    print("Ошибка! Вводи только цифры.")
                    time.sleep(1)

        elif crypto_bank == "q":
            break

        elif crypto_bank == "2":
            try:
                fix_price = price_btc
                sell_price = fix_price * SELL_COMMISSION
                sell_btc = float(input("Сколько ДДос-коинов вы хотите продать?:"))
                if btc >= sell_btc:
                    confirm_sale = input("Вы уверены? [1] - да, [2] - нет \n:")
                    if confirm_sale == "1":
                        profit = int(sell_btc * sell_price)
                        btc -= sell_btc
                        bal += profit
                        print("Продано. С комиссией 30%")
                        time.sleep(2)
                else:
                    print("Недостаточно ДДос-коинов на балансе")
                    time.sleep(2)
                if sell_btc <= 0:
                    print("Вводите положительные числа.")
                    time.sleep(2)
            except ValueError:
                print("Вводите именно число.")
                time.sleep(2)


def mining_wdd():
    """Майнинг ДДос-коинов с риском попасть в полицию."""
    global bal, btc, gpu_level

    clear()
    title_window("Майнинг.wdd")

    print("Подождите...")
    time.sleep(0.5)
    print("Компиляция...")
    time.sleep(1.5)
    print("Компиляция завершена, запуск...")

    for color in ["32", "52", "03", "23", "42", "32", "52", "03", "23", "42", "32", "52", "03", "23", "42", "25"]:
        color_mode(color)
        time.sleep(0.1)

    clear()
    time.sleep(0.7)
    color_mode("2")
    print("Выберите действие: \n[1] - Майнинг ДДос-коинов \n[q] - выйти")

    while True:
        mining_user_choice = input("user/майнинг.wdd>>").lower()
        if mining_user_choice == "1":
            cycle = input("Сколько циклов выполнить? \nuser/майнинг.wdd>>")
            try:
                change_store_police = random.randint(1, 1000)
                cycle_int = int(cycle)

                if change_store_police <= 5:
                    print("🚨🚨🚨🚨🚨")
                    print("ПОЛИЦИЯ НАСТИГЛА ВАС")
                    print("штраф -35 баллов, -все ддос-коины")
                    bal -= POLICE_FINE_BAL
                    btc = 0
                    if bal <= 0:
                        bal = 0
                    break

                for i in range(cycle_int):
                    print("Начало майнинга...")
                    time.sleep(2)
                    base_income = random.uniform(0.05, 0.2)
                    rew_back = base_income * gpu_level
                    rew_back_rounded = round(rew_back, 2)
                    btc = round(btc + rew_back_rounded, 2)
                    print(f"Цикл {i + 1}/{cycle_int} завершено. \nДобыто: {rew_back_rounded}")
                print(f"Циклы были выполнены. Сумма ДДос-коинов на кошельке: {btc}\n")
            except ValueError:
                print("Введите число!!!\n")
        elif mining_user_choice == "q":
            break


def service_mining():
    """Сервис улучшения видеокарты (увеличивает доход от майнинга)."""
    global bal, gpu_level, upgrade_cost_gpu

    while True:
        clear()
        title_window("Service WinDDos")
        color_mode("80")
        print("Сервисный Центр WinDDos")
        print("-" * 50)
        print(f"Баланс: {bal}, Стоимость улучшения: {upgrade_cost_gpu}, Уровень видеокарты {gpu_level}")
        print("[1] - Улучшение видеокарты \n[2] - выход")
        service_choice = input(":")
        if service_choice == "1":
            print("Уверены покупать улучшение? \n[1] - Да \n[2] - Нет (выходит из сервиса): ")
            action_2 = input()
            if action_2 == "1":
                if bal >= upgrade_cost_gpu:
                    print("Покупка...")
                    bal -= upgrade_cost_gpu
                    upgrade_cost_gpu = int(upgrade_cost_gpu * 1.5)
                    gpu_level += 1
                    print(
                        f"Оплачено, Уровень GPU: {gpu_level}, Баланс: {bal} \nP.S. \n"
                        "Я добавлю в будущем улучшения времени майнинга."
                    )
                    time.sleep(3)
                else:
                    print("Недостаточно баллов на балансе. \n(иди работай)")
                    time.sleep(2)
            elif action_2 == "2":
                break
        elif service_choice == "2":
            break


def news():
    """Фоновый поток: генерация случайных новостей, влияющих на цену BTC."""
    global price_btc, current_news_text

    ddos_news_plus = "[DDos-K] - Стоимость ДДос-коина выросла на 5 баллов!"
    ddos_news_minus = "[DDos-K] - Произошла массовая атака майнерами, ДДос-коин упал в цене на 5 баллов"

    standard_news = [
        "Сегодня РКН заблокировал российский мессенджер MAX",
        "О великий def, без тебя нам будет плохо...",
        "Система WinDDoS работает стабильно."
    ]

    while True:
        choice = random.randint(1, 20)
        if choice == 1:
            current_news_text = ddos_news_plus
            price_btc += 5
        elif choice == 2:
            current_news_text = ddos_news_minus
            price_btc -= 5
        else:
            current_news_text = random.choice(standard_news)
        time.sleep(NEWS_UPDATE_INTERVAL)


def auto_save():
    """Фоновый поток: автоматическое сохранение игры каждые 7 секунд."""
    while True:
        time.sleep(AUTO_SAVE_INTERVAL)
        save_game()


def main_wdd():
    """Главное меню игры."""
    global current_news_text, btc, bal

    while True:
        title_window("Winddos main")
        clear()
        color_mode("07")
        print(
            "Mikrosoft Winddos [Version уйуйуйуйуй] \n"
            "(c) Корпорация Майкрософт (Mikrosoft Korporation). Все права не защищены."
        )
        print("-" * 37)
        print(f"Ваш баланс равен = {bal}")
        print(f"Количество ДДос-коинов у вас = {btc}")
        print("-" * 37)
        print("Новости:")
        print(current_news_text)
        print("Обновление новостей происходит раз в 2 секунды (нажмите Enter чтобы обновить).")
        print("-" * 37)
        print("Выберите режим из 3-х")
        user_choice = input(
            "[1] - классический казик\n"
            "[2] - слоты\n"
            "[3] - покупка криптовалют\n"
            "[4] - Майнинг\n"
            "[5] - Сервис улучшения майнинга\n"
            "[0] - Выйти из программы (ОБЯЗАТЕЛЬНО ДЛЯ СОХРАНЕНИЯ).\n\n:"
        )

        if user_choice == "0":
            save_game()
            break
        elif user_choice == "1":
            classic_casino()
        elif user_choice == "2":
            slots_casino()
        elif user_choice == "3":
            btc_sell_buy()
        elif user_choice == "4":
            mining_wdd()
        elif user_choice == "5":
            service_mining()


if __name__ == '__main__':
    # Запуск фоновых потоков
    threading.Thread(target=course_btc, daemon=True).start()
    threading.Thread(target=news, daemon=True).start()
    threading.Thread(target=auto_save, daemon=True).start()

    load_game()
    main_wdd()