---
tags:
  - database
  - postgresql
  - sql
  - backend
---

> [!tip] Как пройти практику в pgAdmin
> Для одного сквозного примера достаточно новой пустой базы `pg_lab`. В дереве слева нажимаем правой кнопкой на **Databases → Create → Database…**, вводим имя, сохраняем и открываем **Query Tool** именно у этой базы. Имя роли на снимках — `student`, у вас оно будет своим. Подойдёт роль владельца учебной базы. Для отдельного опыта с ролями в главе 12 потребуются дополнительные права.
>
> Для сквозного примера запускаем только блоки под заголовками **«Практика»** по порядку. Вставляем по одному блоку в пустой редактор или выделяем нужный блок целиком и нажимаем **F5**. Оставляем включённым **Auto commit**. Результат последней выборки появляется в **Data Output**, сообщения о выполнении и ошибки — в **Messages**. После создания объектов обновляем соответствующий узел через **Refresh**.
>
> Сначала проверяем [[#Практика 1. Где выполняется запрос|подключение]], потом один раз создаём [[#Практика 2. Магазин и его ограничения|схему shop]]. В опытах с `BEGIN` выполняем указанный `ROLLBACK` в той же вкладке. Для повторного прохождения с нуля можно создать другую пустую базу. Снимки сделаны в pgAdmin 4 версии 9.19 на PostgreSQL 19.0. В конце каждого опыта есть ссылка на следующий, чтобы пройти практику отдельно от теории.

В главах 1–6 сохранены отдельные примеры из [руководства Metanit](https://metanit.com/sql/postgresql/). В них одни и те же имена могут обозначать разные учебные таблицы. В главах 7–15 также встречаются фрагменты для условной схемы `app` и инструкции для терминала. Они поясняют отдельные приёмы и не входят в последовательность команд для `pg_lab`.

**Маршрут по статье**

- Начало работы и SQL — [[#Глава 1. Введение в PostgreSQL|подключение]], [[#Глава 2. Определение структуры данных|структура]], [[#Глава 3. Операции с данными|изменения]], [[#Глава 4. Запросы|запросы]], [[#Глава 5. Специальные и пользовательские типы|типы]], [[#Глава 6. Соединение таблиц|соединения]].
- Объекты и выполнение — [[#Глава 7. Представления|представления]], [[#Глава 8. Транзакции и конкурентный доступ|транзакции]], [[#Глава 9. Функции, процедуры и триггеры|функции и триггеры]], [[#Глава 10. Индексы и планы запросов|планы]], [[#Глава 11. Хранение и диагностика|диагностика]].
- Проектирование и эксплуатация — [[#Глава 12. Роли и права|права]], [[#Глава 13. Изменение схемы и секционирование|секции]], [[#Глава 14. Репликация и восстановление|репликация]], [[#Глава 15. Шардирование|шарды]].

## Глава 1. Введение в PostgreSQL

### Что такое PostgreSQL. Установка сервера

PostgreSQL - опенсурсная объектно-реляционная СУБД с транзакциями, ограничениями целостности, расширяемой системой типов, индексами, JSON, полнотекстовым поиском и средствами конкурентной работы. Она работает по клиент-серверной модели: сервер хранит данные и выполняет запросы, а `psql`, pgAdmin и приложения подключаются к нему по сети или через локальный Unix-сокет.

Установка сервера через Homebrew на примере PostgreSQL 18. В практикуме ниже запущен сервер 19. При выборе пакета подставляем нужную основную версию.

```bash
brew install postgresql@18
brew services start postgresql@18
```

Проверка клиента, сервера и готовности подключения:

```bash
psql --version
pg_isready -h localhost -p 5432
psql -d postgres
```

```sql
show server_version;
select version();
```

### Графический клиент pgAdmin

pgAdmin — графический клиент и средство администрирования PostgreSQL. Он позволяет регистрировать серверы, просматривать базы, схемы и таблицы, выполнять SQL, изучать планы запросов и управлять ролями.

Установка pgAdmin через APT в Debian или Ubuntu. Это отдельная инструкция для Linux, на macOS этот блок пропускаем.

```bash
curl -fsS https://www.pgadmin.org/static/packages_pgadmin_org.pub | sudo gpg --dearmor -o /usr/share/keyrings/packages-pgadmin-org.gpg

sudo sh -c 'echo "deb [signed-by=/usr/share/keyrings/packages-pgadmin-org.gpg] https://ftp.postgresql.org/pub/pgadmin/pgadmin4/apt/$(lsb_release -cs) pgadmin4 main" > /etc/apt/sources.list.d/pgadmin4.list && apt update'

sudo apt install pgadmin4
```

#### Настройка

1. Регистрируем сервер

![](../_png/file-20261209194314832.png)

2. Далее на вкладке `General` зададим произвольное понятное имя подключения

![](../_png/file-20261209194457618.png)

3. На вкладке `Connection` для локального сервера укажем: имя `localhost`, порт `5432`, служебную базу `postgres`, имя существующей роли и её пароль, если он требуется. При установке через Homebrew имя начальной роли обычно совпадает с именем пользователя ОС.

![](../_png/file-20261209195016966.png)

#### Управление БД

После подключения в левой панели Object Explorer появится дерево объектов.

В частности, в узле Databases мы можем увидеть все имеющиеся базы данных. В новой установке здесь обычно видна база `postgres`. Служебные шаблоны могут быть скрыты.

Узел Login/Group Roles содержит роли, в том числе роли с правом входа.

И третий узел - Tablespaces позволяет управлять местом хранения файлов баз данных.

Внутри базы находятся схемы, а уже внутри схем — таблицы, представления, функции и другие объекты.

![](../_png/file-20261209195302373.png)

Базу можно создать через контекстное меню `Databases` → `Create` → `Database`.

![](../_png/file-20261209195338312.png)

![](../_png/file-20261209195357319.png)

![](../_png/file-20261209195417135.png)

### Запросы SQL в pgAdmin

Как правило, работа с базой данных осуществляется с помощью специального языка запросов - SQL. Рассмотрим, как выполнять простейшие SQL-запросы к базе данных в pgAdmin.

Query Tool выполняет SQL в контексте выбранной базы данных.

![](../_png/file-20261209195934976.png)

Фактически весь код разбивается на две части. Первая часть - инструкция `CREATE TABLE`, которая создает таблицу users с тремя столбцами id, name и age. И вторая часть - инструкция `INSERT`, которая добавляет в таблицу одну строку.

Для выполнения нажимаем F5.

Это стандартный метод выполнения запросов к БД, которого будем придерживаться и дальше.

```sql
CREATE TABLE users (
	id SERIAL PRIMARY KEY,
	name CHARACTER VARYING(30),
	age INTEGER
);

INSERT INTO users (name, age) VALUES ('Tom', 23)
```

```
INSERT 0 1

Query returned successfully in 19 msec.
```

![](../_png/file-20261209201001087.png)

Следует отметить, что для каждой таблицы определяется схема. При стандартном пути поиска и отсутствии одноимённой пользовательской схемы таблица попадёт в `public`. Поэтому чтобы найти таблицу, нам надо обратиться к узлу базы данных, раскрыть его, далее выбрать подузел Schemas, в нем подузел public (название схема), и далее в нем подузел Tables, который представляет все таблицы, ассоциированные со схемой public:

![](../_png/file-20261209201055146.png)

Далее получим наши столбцы:

```sql
select id, name, age
from users;

-- более короткий эквивалент:

SELECT * FROM users
```

![](../_png/file-20261209201135624.png)

### Консольный клиент psql

Консольный клиент `psql` представляет еще один способ взаимодействия с сервером PostgreSQL, которым удобно пользоваться на серверах.

Подключение к нашей локальной базе:

- `-W` -  запрашивает пароль интерактивно. Для автоматизации используют защищённый файл `.pgpass` с правами `0600` либо менеджер секретов.
- `-d` - название базы
- `-h` - хост
- `-p` - порт
- `-U` - пользователь

```bash
psql -d postgres -h localhost -p 5432 -U zeizel -W
```

В итоге, после ввода пароля, мы перейдём на консоль для взаимодействия с консолью сервера БД

```bash
Password:
psql (16.16 (Homebrew), server 19.0 (Homebrew))
WARNING: psql major version 16, server major version 19.
         Some psql features might not work.
Type "help" for help.

postgres=#
```

Здесь клиент версии 16 подключился к серверу 19. Для совместимости метакоманд удобнее использовать клиент той же основной версии, что и сервер. Для практики в Query Tool отдельный клиент `psql` не понадобится.

Полезные метакоманды:

```text
\conninfo          текущее подключение
\l                 список баз данных
\c app_db          подключиться к другой базе
\dn                список схем
\dt public.*       список таблиц схемы public
\d public.users    описание таблицы
\timing on         измерять время запросов
\q                 выйти
```

Далее заполним SQL команду. Все запросы завершаются точкой с запятой, как в этом примере. Метакоманды `psql` выполняем без неё в конце - этим они и отличаются.

```sql
create database test2;
```

Подключаемся метакомандой

```text
\c test2
```

Далее создадим таблицу командой:

```sql
create table users (id serial primary key, name character varying(30), age integer);
```

Добавляем данные в таблицу:

```sql
insert into users (name, age) values ('Tom', 23);
```

Получаем данные:

```sql
select * from users;
```

![Добавление и чтение данных в psql](https://metanit.com/sql/postgresql/pics/psql4.png)

### Практика 1. Где выполняется запрос

Кластер PostgreSQL — набор баз, которыми управляет один экземпляр сервера. При инициализации обычно создаются служебная БД `postgres` и две базы-шаблона. Из `template1` по умолчанию копируется структура новой базы, а `template0` позволяет получить исходный шаблон. В дереве pgAdmin шаблоны могут быть скрыты.

Роли общие для кластера. Внутри выбранной базы есть схемы, а внутри схем — таблицы, индексы, функции и представления. Вкладка Query Tool держит соединение с базой. Один сеанс может последовательно выполнить множество транзакций.

```sql
select current_database() as db, current_user as role_name,
       current_schema() as schema_name,
       current_setting('search_path') as search_path,
       split_part(current_setting('server_version'), ' ', 1) as version;
```

![Query Tool показывает текущую базу, роль, схему, путь поиска и версию сервера](../_png/pg-lab-01-session.png)

Если в колонке `db` видим `postgres`, открываем Query Tool заново у `pg_lab`. В типичном `search_path` сначала проверяется схема с именем текущего пользователя, затем `public`. Это объясняет, почему одна и та же команда без имени схемы у разных ролей может обращаться к разным таблицам. В практикуме будем явно писать `shop.orders`.

[Базы данных и схемы](https://www.postgresql.org/docs/19/ddl-schemas.html)

Дальше → [[#Практика 2. Магазин и его ограничения|Практика 2. Магазин и его ограничения]]

---

## Глава 2. Определение структуры данных

### Создание и удаление базы данных

База данных в PostgreSQL — изолированное пространство объектов внутри одного кластера сервера. Соединение всегда открывается с конкретной базой; обычный SQL-запрос не обращается к таблице другой базы напрямую.

В pgAdmin Query Tool нужно открыть из любой уже существующей базы, например `postgres`.

![Выбор Query Tool для создания базы](https://metanit.com/sql/postgresql/pics/2.1.png)

Отдельный пример с уже существующей ролью `app_owner`. Для учебной базы `pg_lab` он не нужен. Создадим базу с явным владельцем. Выполнять это должна роль с атрибутом `CREATEDB` или суперпользователь:

```sql
create database users_db owner app_owner;
```

![Выполнение CREATE DATABASE в pgAdmin](https://metanit.com/sql/postgresql/pics/2.2.png)

После обновления узла `Databases` новая база появляется в дереве.

![Обновление списка баз данных в pgAdmin](https://metanit.com/sql/postgresql/pics/2.3.png)

![Созданная база данных в pgAdmin](https://metanit.com/sql/postgresql/pics/2.4.png)

У `create database` есть параметры кодировки, локали, шаблона и табличного пространства, но менять их следует осознанно: часть параметров определяется шаблоном и не изменяется после создания. Для большинства проектов подходят UTF-8 и настройки локали, выбранные при инициализации кластера.

Удаление базы необратимо и требует завершить активные соединения. Подключаться при этом нужно к другой базе:

```sql
drop database users_db with (force);
```

`with (force)` разрывает доступные серверу соединения, но не превращает операцию в безопасную: перед удалением всё равно проверяют имя окружения, наличие резервной копии и владельца данных. Если база нужна временно, часто безопаснее создать отдельную тестовую базу и удалять только её автоматизированным скриптом.

### Создание и удаление таблиц

Таблица задаёт структуру строк: для каждого столбца определяются имя, тип и ограничения. В production-схеме имена обычно пишут в `snake_case` без кавычек: PostgreSQL приводит некавыченные идентификаторы к нижнему регистру, тогда как `"MixedCase"` придётся всегда заключать в кавычки.

![Открытие Query Tool для создания таблицы](https://metanit.com/sql/postgresql/pics/2.5.png)

```sql
create table customers (
    id bigint generated always as identity primary key,
    first_name text not null,
    last_name text not null,
    email text,
    age integer check (age >= 0)
);
```

![Созданная таблица customers в pgAdmin](https://metanit.com/sql/postgresql/pics/2.6.png)

`create table if not exists` подавляет ошибку существования, но не проверяет совпадение уже имеющейся структуры с ожидаемой. Для последовательного изменения схемы используют миграции.

```sql
create table if not exists audit_events (
    id bigint generated always as identity primary key,
    payload jsonb not null,
    created_at timestamptz not null default now()
);
```

Удаление таблицы уничтожает её данные, индексы и принадлежащие ей ограничения:

```sql
drop table customers;
```

`drop table ... cascade` дополнительно удаляет зависимые объекты. Применять `cascade` без просмотра зависимостей опасно; в миграциях лучше перечислять ожидаемые изменения явно.

### Типы данных в PostgreSQL

Тип ограничивает допустимые значения и определяет операции, индексы и формат хранения. Чем точнее тип соответствует предметной области, тем меньше проверок остаётся приложению.

**Целые и вещественные числа.** `smallint`, `integer` и `bigint` хранят целые числа размером 2, 4 и 8 байт. `real` и `double precision` используют двоичную плавающую точку и подходят для приближённых вычислений. Для денег и других точных десятичных величин обычно применяют `numeric(p, s)`, где `p` — общая точность, а `s` — масштаб. Тип `money` зависит от локали вывода и часто неудобен для обмена данными.

**Автогенерируемые ключи.** `smallserial`, `serial` и `bigserial` — исторические псевдотипы, создающие последовательность и `default nextval(...)`. В новой схеме предпочтительнее стандартный identity-столбец:

```sql
create table products (
    id bigint generated always as identity primary key,
    name text not null,
    stock integer not null default 0 check (stock >= 0),
    price numeric(12, 2) not null check (price >= 0)
);
```

`generated always` запрещает случайную ручную подстановку идентификатора; при осознанном импорте её можно разрешить через `overriding system value`. Вариант `generated by default` допускает ручное значение сразу.

**Строки и байты.** `text` хранит строку произвольной длины. `varchar(n)` добавляет проверку максимальной длины, но обычно не быстрее `text`. `char(n)` дополняет значение пробелами до фиксированной длины и нужен редко. `bytea` хранит двоичные данные; крупные файлы часто выгоднее держать в объектном хранилище, оставляя в БД метаданные и ссылку.

**Дата и время.** `date` хранит дату, `time` — время суток, `interval` — длительность. `timestamp without time zone` не обозначает временную зону и подходит для «настенных» значений вроде времени открытия. `timestamptz` хранит конкретный момент времени, нормализованный внутренне; исходное имя зоны (`Europe/Moscow`) он не сохраняет, а выводит момент в зоне текущей сессии. Для событий обычно выбирают `timestamptz`:

```sql
create table events (
    id bigint generated always as identity primary key,
    starts_at timestamptz not null,
    created_at timestamptz not null default now()
);

set timezone = 'Europe/Moscow';

insert into events (starts_at)
values ('2026-08-23 18:00:00+03:00');
```

**Логические значения.** `boolean` хранит `true`, `false` или `null`, если столбец допускает отсутствие значения.

**Сетевые типы.** `inet` хранит IPv4/IPv6-адрес и при необходимости длину маски, сохраняя биты узла. `cidr` представляет именно сеть и требует, чтобы биты узла были нулевыми. Также доступны `macaddr` и `macaddr8`.

```sql
select
    '192.168.1.15/24'::inet as host_address,
    '192.168.1.0/24'::cidr as network;
```

**UUID.** `uuid` занимает 16 байт и проверяет формат. В PostgreSQL 18 функция `uuidv7()` создаёт UUID версии 7, удобный для новых распределённых идентификаторов; `gen_random_uuid()` создаёт UUID версии 4.

```sql
create table api_keys (
    id uuid primary key default uuidv7(),
    label text not null
);
```

**JSON.** `json` сохраняет исходный текст почти без преобразования. `jsonb` хранит разобранное бинарное представление, не сохраняет пробелы и порядок ключей, а при повторяющихся ключах оставляет одно значение. Для запросов и индексации обычно выбирают `jsonb`:

```sql
create table documents (
    id bigint generated always as identity primary key,
    body jsonb not null check (jsonb_typeof(body) = 'object')
);

create index documents_body_gin_idx
on documents using gin (body);
```

PostgreSQL также поддерживает массивы, диапазоны, геометрические, полнотекстовые, XML, перечислимые и пользовательские типы. Выбор типа должен следовать смыслу данных, а не только их внешнему виду: телефон — `text`, сумма — `numeric`, IP-адрес — `inet`, структурированный документ для запросов — `jsonb`.

### Ограничения столбцов и таблиц

Ограничения защищают инварианты независимо от того, какое приложение записывает данные. Им полезно давать устойчивые имена: это упрощает миграции и диагностику.

`primary key` одновременно требует уникальность и `not null`; ключ может состоять из нескольких столбцов. Identity отвечает только за генерацию числа и сам по себе не делает столбец ключом.

```sql
create table order_lines (
    order_id bigint not null,
    product_id bigint not null,
    quantity integer not null check (quantity > 0),
    unit_price numeric(12, 2) not null check (unit_price >= 0),
    constraint order_lines_pk primary key (order_id, product_id)
);
```

`unique` запрещает дубли значений, но в PostgreSQL по умолчанию считает `null` не равным другому `null`, поэтому допускает несколько строк без значения. Если отсутствие значения тоже должно встречаться один раз, используйте `nulls not distinct`:

```sql
create table customers (
    id bigint generated always as identity,
    email text,
    phone text,
    constraint customers_pk primary key (id),
    constraint customers_email_uq unique nulls not distinct (email),
    constraint customers_phone_uq unique (phone)
);
```

`not null` требует наличие значения. `default` вычисляет значение, когда столбец отсутствует в `insert` или указан оператор `default`; явный `null` значение по умолчанию не включает.

```sql
create table tasks (
    id bigint generated always as identity primary key,
    title text not null,
    status text not null default 'new',
    created_at timestamptz not null default now()
);
```

`check` принимает строку, если условие равно `true` **или** `unknown`. Поэтому проверка `check (age >= 0)` сама по себе допускает `null`; если значение обязательно, дополнительно нужен `not null`.

```sql
create table profiles (
    user_id bigint primary key,
    age integer not null,
    email text not null,
    constraint profiles_age_ck check (age between 0 and 130),
    constraint profiles_email_ck check (email <> '')
);
```

Ограничения видны в pgAdmin и системных каталогах.

![Список ограничений таблицы в pgAdmin](https://metanit.com/sql/postgresql/pics/2.7.png)

Получить определения ограничений программно:

```sql
select
    conname,
    pg_get_constraintdef(oid) as definition
from pg_constraint
where conrelid = 'public.profiles'::regclass
order by conname;
```

### Внешние ключи

Внешний ключ требует, чтобы значение в дочерней таблице соответствовало первичному или уникальному ключу родительской таблицы. Он предотвращает «осиротевшие» ссылки, но не создаёт индекс на дочерних столбцах автоматически.

```sql
create table customers (
    id bigint generated always as identity primary key,
    name text not null
);

create table orders (
    id bigint generated always as identity primary key,
    customer_id bigint not null,
    quantity integer not null check (quantity > 0),
    constraint orders_customer_fk
        foreign key (customer_id)
        references customers (id)
        on delete restrict
);

create index orders_customer_id_idx
on orders (customer_id);
```

Индекс на `orders.customer_id` ускоряет соединения и проверку зависимых строк при изменении или удалении клиента. Для маленькой таблицы он может быть несущественным, но в рабочей схеме такой индекс обычно нужен.

Действия при изменении родительской строки:

- `no action` — вариант по умолчанию; проверка может быть отложенной у deferrable-ограничения;
- `restrict` — запрещает действие без возможности отложить эту проверку;
- `cascade` — переносит обновление ключа или удаляет зависимые строки;
- `set null` — записывает `null`, поэтому дочерний столбец должен его допускать;
- `set default` — записывает значение по умолчанию, которое всё равно должно ссылаться на существующую родительскую строку.

Каскадное удаление удобно для объектов, не имеющих смысла без владельца, но способно удалить большой граф данных. Выбор действия — часть бизнес-модели, а не техническая формальность.

```sql
create table order_items (
    order_id bigint not null,
    line_no integer not null,
    product_name text not null,
    constraint order_items_pk primary key (order_id, line_no),
    constraint order_items_order_fk
        foreign key (order_id)
        references orders (id)
        on delete cascade
);

create index order_items_order_id_idx
on order_items (order_id);
```

Для циклической загрузки данных ограничение можно сделать `deferrable initially deferred`, чтобы оно проверялось в конце транзакции. Отключать внешние ключи ради обычного импорта не следует.

### Изменение таблиц

`alter table` добавляет, удаляет и переименовывает столбцы, меняет типы, значения по умолчанию и ограничения. В рабочей базе изменение оценивают не только синтаксически: операция может переписать таблицу, долго удерживать блокировку или перестать помещаться в допустимое окно обслуживания.

Добавление nullable-столбца:

```sql
alter table customers
add column phone text;
```

Если существующие строки должны получить обязательное значение, безопасный многошаговый вариант удобнее одной тяжёлой миграции:

```sql
alter table customers
add column status text;

update customers
set status = 'active'
where status is null;

alter table customers
alter column status set default 'active';

alter table customers
alter column status set not null;
```

Удаление и переименование:

```sql
alter table customers
drop column phone;

alter table customers
rename column status to account_status;

alter table customers
rename to users;
```

При изменении типа PostgreSQL пытается выполнить неявное преобразование. Если его нет или нужна особая логика, задают `using`:

```sql
alter table users
alter column age type smallint
using age::smallint;
```

Именованные ограничения проще удалять и заменять:

```sql
alter table users
add constraint users_age_ck check (age between 0 and 130) not valid;

alter table users
validate constraint users_age_ck;

alter table users
drop constraint users_age_ck;
```

`not valid` позволяет добавить `check` или внешний ключ без немедленного полного сканирования старых строк; новые изменения уже проверяются. Затем `validate constraint` отдельно проверяет накопленные данные с более мягким профилем блокировок. Конкретный план миграции всё равно нужно испытывать на объёме, близком к production.

### Практика 2. Магазин и его ограничения

Начнём с вопроса, что обозначает строка. В таблице `orders` это заказ, в `items` — один вид товара в заказе, в `payments` — отдельная оплата. Один заказ может включать несколько позиций и оплачиваться частями. Если записать всё в одну таблицу, придётся повторять данные и легко ошибиться при подсчёте суммы. Теорию ключей и нормализации см. в [[database#Проектирование реляционных БД]].

| Связь | Правило |
|---|---|
| Покупатель → заказы | Один покупатель может иметь несколько заказов или ни одного |
| Заказ → позиции ← товар | Пара `(order_id, product_id)` уникальна. Повторные единицы учитываем в `qty` |
| Заказ → платежи | Разрешены несколько платежей на одну сумму |
| Организация → покупатели | Составной внешний ключ исключает заказ, где `tenant_id` не совпадает с организацией покупателя |

**Подготовка.** Выполняем следующий блок целиком один раз в пустой `pg_lab`. Все имена и цены условные. При ошибке открытой транзакции выполняем `ROLLBACK` и проверяем первое сообщение об ошибке. Если схема уже была успешно создана, переходим сразу к проверке.

```sql
begin;
create schema shop;

create table shop.customers (
    id int primary key,
    name text not null,
    tenant_id int not null,
    unique (tenant_id, id)
);

create table shop.products (
    id int primary key,
    name text not null,
    price numeric(10,2) not null check (price > 0),
    stock int not null check (stock >= 0),
    attrs jsonb not null default '{}' check (jsonb_typeof(attrs) = 'object')
);

create table shop.orders (
    id int primary key,
    tenant_id int not null,
    customer_id int not null,
    placed_at timestamptz not null,
    status text not null check (status in ('new', 'paid', 'cancelled')),
    foreign key (tenant_id, customer_id)
        references shop.customers (tenant_id, id)
);

create table shop.items (
    order_id int references shop.orders on delete cascade,
    product_id int references shop.products,
    qty int not null check (qty > 0),
    unit_price numeric(10,2) not null check (unit_price > 0),
    amount numeric(12,2) generated always as (qty * unit_price) stored,
    primary key (order_id, product_id)
);

create table shop.payments (
    id int primary key,
    order_id int not null references shop.orders,
    amount numeric(12,2) not null check (amount > 0)
);

insert into shop.customers values
    (1, 'Анна', 10), (2, 'Олег', 20), (3, 'Ира', 10);

insert into shop.products values
    (1, 'Кружка', 400, 1, '{"color":"blue","volume":300}'),
    (2, 'Чай', 250, 8, '{"origin":"India"}'),
    (3, 'Сито', 100, 4, '{"color":null}');

insert into shop.orders values
    (101, 10, 1, '2026-03-01 10:00+03', 'paid'),
    (102, 10, 1, '2026-03-02 10:00+03', 'paid'),
    (103, 10, 1, '2026-03-02 10:00+03', 'new'),
    (104, 20, 2, '2026-03-01 23:30+03', 'paid');

insert into shop.items (order_id, product_id, qty, unit_price) values
    (101, 1, 1, 400), (101, 2, 2, 250), (101, 3, 1, 100),
    (102, 2, 1, 250), (103, 3, 1, 100), (104, 1, 2, 400);

insert into shop.payments values
    (1, 101, 500), (2, 101, 500), (3, 102, 250), (4, 104, 800);
commit;
```

В **Schemas → shop → Tables** появятся пять таблиц. Раскроем **items → Constraints**. Тот же набор ключей можно найти через стандартные представления `information_schema`. Каталог `pg_catalog` дополняет их внутренними сведениями PostgreSQL, например способом хранения таблицы.

```sql
select constraint_name, constraint_type
from information_schema.table_constraints
where table_schema = 'shop' and table_name = 'items'
  and constraint_type in ('PRIMARY KEY', 'FOREIGN KEY')
order by constraint_name;
```

![Первичный ключ и две ссылки таблицы shop.items в information_schema](../_png/pg-lab-02-keys.png)

Теперь проверим позиции первого заказа.

```sql
select i.order_id, p.name, i.qty, i.unit_price, i.amount
from shop.items i
join shop.products p on p.id = i.product_id
where i.order_id = 101
order by i.product_id;
```

![Три позиции первого заказа со стоимостью 400, 500 и 100](../_png/pg-lab-02-items.png)

Цена продажи `unit_price` принадлежит позиции и остаётся прежней при изменении каталога. `amount` вычисляется из столбцов той же строки при записи. У двух пачек чая по 250 сумма равна 500. Общий итог 1000 зависит от нескольких строк, его получим агрегатом. Для сравнения, `DEFAULT` срабатывает при подстановке значения по умолчанию, а `IDENTITY` выдаёт номер из последовательности. Здесь фиксируем номера вручную, чтобы результаты каждого опыта легко сверялись со снимками.

При удалении заказа каскад затрагивает его позиции. Ссылка из платежей не разрешит удалить оплаченный заказ, пока есть зависимые платежи. Удаление самой таблицы с `DROP … CASCADE` имеет другую область действия и способно удалить зависимые объекты схемы.

Дальше → [[#Практика 3. Последний товар и изменение цен|Практика 3. Последний товар и изменение цен]]

---

## Глава 3. Операции с данными

### Добавление данных. Команда Insert

`insert` создаёт строки. Почти всегда следует явно перечислять столбцы: тогда добавление нового столбца или изменение физического порядка не ломает запрос.

```sql
create table products (
    id bigint generated always as identity primary key,
    product_name text not null,
    manufacturer text not null,
    product_count integer not null default 0 check (product_count >= 0),
    price numeric(12, 2) not null check (price >= 0),
    constraint products_name_manufacturer_uq
        unique (product_name, manufacturer)
);

insert into products (
    product_name,
    manufacturer,
    product_count,
    price
)
values ('Galaxy S9', 'Samsung', 4, 63000.00);
```

![Результат INSERT в pgAdmin](https://metanit.com/sql/postgresql/pics/3.1.png)

Несколько строк передаются одним списком `values`. Это сокращает сетевые обращения и обычно эффективнее последовательности одиночных вставок:

```sql
insert into products (
    product_name,
    manufacturer,
    product_count,
    price
)
values
    ('iPhone 6', 'Apple', 3, 36000.00),
    ('Galaxy S8', 'Samsung', 2, 46000.00),
    ('Galaxy S8 Plus', 'Samsung', 1, 56000.00)
returning id, product_name;
```

`returning` отдаёт фактически записанные значения, включая identity, defaults и изменения триггеров. Это надёжнее отдельного запроса «последнего идентификатора».

![Возвращение созданного идентификатора через RETURNING](https://metanit.com/sql/postgresql/pics/3.2.png)

Для конфликта с уникальным ограничением PostgreSQL поддерживает атомарный upsert:

```sql
insert into products (
    product_name,
    manufacturer,
    product_count,
    price
)
values ('Galaxy S9', 'Samsung', 2, 62000.00)
on conflict (product_name, manufacturer)
do update
set
    product_count = products.product_count + excluded.product_count,
    price = excluded.price
returning id, product_count, price;
```

`on conflict` привязан к уникальному индексу или ограничению и специально решает конкурентный конфликт вставки. `merge` поддерживает более общую ветвящуюся синхронизацию источника и цели, но не является механической заменой upsert: его конкурентное поведение и подходящее уникальное ограничение нужно анализировать отдельно.

```sql
merge into products as target
using (
    values ('Pixel 10', 'Google', 5, 79900.00)
) as source (product_name, manufacturer, product_count, price)
on target.product_name = source.product_name
and target.manufacturer = source.manufacturer
when matched then
    update set
        product_count = source.product_count,
        price = source.price
when not matched then
    insert (product_name, manufacturer, product_count, price)
    values (
        source.product_name,
        source.manufacturer,
        source.product_count,
        source.price
    );
```

Для массовой загрузки предназначен `copy`. Серверный `copy from '/path/file.csv'` читает файл от имени ОС-пользователя сервера и требует серверных прав. Метакоманда `\copy` читает локальный файл клиента и обычно удобнее:

```text
\copy products (product_name, manufacturer, product_count, price) from './products.csv' with (format csv, header true)
```

Импорт выполняют в контролируемой транзакции, проверяют кодировку, разделители, `null` и ограничения. Для недоверенных данных полезна staging-таблица, из которой валидные строки затем переносятся в основную схему.

### Получение данных. Команда Select

`select` формирует результирующий набор. Для прикладного кода лучше перечислять нужные столбцы: `select *` затрудняет контроль контракта и может переносить лишние данные.

```sql
select
    id,
    product_name,
    manufacturer,
    product_count,
    price
from products;
```

![Выбор всех данных таблицы products](https://metanit.com/sql/postgresql/pics/3.3.png)

```sql
select product_name, price
from products;
```

![Выбор отдельных столбцов таблицы](https://metanit.com/sql/postgresql/pics/3.4.png)

В списке `select` разрешены выражения. Псевдоним `as` задаёт имя вычисляемого столбца в результате:

```sql
select
    product_name,
    manufacturer,
    product_count,
    price,
    price * product_count as total_value
from products;
```

![Псевдонимы и вычисляемые столбцы SELECT](https://metanit.com/sql/postgresql/pics/3.5.png)

SQL не гарантирует порядок строк без `order by`. Даже если результат сегодня выглядит отсортированным по `id`, план выполнения или состояние таблицы может изменить порядок.

```sql
select id, product_name, price
from products
order by price desc, id asc;
```

В реальном приложении значения не склеивают со строкой SQL: параметры передаются средствами драйвера. Это сохраняет типизацию протокола и предотвращает SQL-инъекции.

### Фильтрация. WHERE

`where` оставляет строки, для которых условие истинно. Основные сравнения: `=`, `<>` или `!=`, `<`, `>`, `<=`, `>=`.

```sql
select id, product_name, manufacturer, price
from products
where manufacturer = 'Apple';
```

![Фильтрация товаров по производителю](https://metanit.com/sql/postgresql/pics/3.6.png)

Строковые сравнения зависят от collation и чувствительны к регистру в обычном `=`. Для нечувствительного поиска часто применяют `lower(...)`, `ilike` или специализированный тип/индекс, но способ должен соответствовать правилам конкретной предметной области.

```sql
select id, product_name, price
from products
where price < 39000.00;

select id, product_name, price, product_count
from products
where price * product_count > 90000.00;
```

![Фильтрация по вычисляемому условию](https://metanit.com/sql/postgresql/pics/3.7.png)

Условия соединяются операторами `and`, `or` и `not`. У `and` приоритет выше, чем у `or`, поэтому смешанные условия лучше явно группировать скобками.

```sql
select id, product_name, manufacturer, price
from products
where manufacturer = 'Samsung'
  and price > 50000.00;
```

![Логическое условие AND](https://metanit.com/sql/postgresql/pics/3.8.png)

```sql
select id, product_name, manufacturer, price
from products
where manufacturer = 'Samsung'
   or price > 50000.00;
```

![Логическое условие OR](https://metanit.com/sql/postgresql/pics/3.9.png)

```sql
select id, product_name, manufacturer
from products
where manufacturer <> 'Samsung';
```

![Логическое отрицание условия](https://metanit.com/sql/postgresql/pics/3.10.png)

`null` означает неизвестное или отсутствующее значение. Сравнения `column = null` и `column <> null` дают `unknown`, а не `true`; нужны `is null` и `is not null`:

```sql
select id, product_name
from products
where product_count is null;

select id, product_name
from products
where product_count is not null;
```

Это проявление трёхзначной логики SQL: условие может быть `true`, `false` или `unknown`. Оператор `is distinct from` полезен, когда `null` требуется сравнивать как обычное сопоставимое состояние:

```sql
select id, product_name
from products
where manufacturer is distinct from 'Samsung';
```

### Обновление данных. Команда UPDATE

`update` изменяет существующие строки. Без `where` обновляются все строки таблицы, поэтому перед массовой операцией полезно выполнить `select` с тем же условием и проверить ожидаемое количество. Ниже показан учебный откат: `commit` выполняют только после проверки результата.

```sql
begin;

update products
set price = price + 3000.00
returning id, product_name, price;

rollback;
```

![Массовое обновление цен через UPDATE](https://metanit.com/sql/postgresql/pics/3.11.png)

Ограниченное обновление:

```sql
update products
set manufacturer = 'Samsung Inc.'
where manufacturer = 'Samsung'
returning id, product_name, manufacturer;
```

![Обновление строк с условием WHERE](https://metanit.com/sql/postgresql/pics/3.12.png)

Одним запросом можно изменить несколько столбцов. Выражения справа вычисляются по исходной версии строки, а `returning` показывает итог:

```sql
update products
set
    manufacturer = 'Samsung',
    product_count = product_count + 3
where manufacturer = 'Samsung Inc.'
returning id, manufacturer, product_count;
```

Критичное изменение выполняют в транзакции. Сначала можно проверить строки и заблокировать их от конкурентного изменения:

```sql
begin;

select id, product_name, price
from products
where manufacturer = 'Apple'
for update;

update products
set price = round(price * 1.05, 2)
where manufacturer = 'Apple'
returning id, price;

commit;
```

Долгая транзакция удерживает блокировки и старые версии строк, поэтому пользовательскую проверку нельзя оставлять открытой на неопределённое время.

### Удаление данных. Команда DELETE

`delete` удаляет строки, соответствующие `where`. Как и у `update`, отсутствие условия означает действие над всей таблицей.

```sql
delete from products
where manufacturer = 'Apple'
returning id, product_name;
```

![Удаление строк через DELETE](https://metanit.com/sql/postgresql/pics/3.13.png)

Составное условие:

```sql
delete from products
where manufacturer = 'HTC'
  and price < 15000.00
returning id, product_name;
```

Удаление всех строк сохраняет саму таблицу. В учебном примере используем транзакцию и откат; `commit` допустим только после проверки возвращённых идентификаторов:

```sql
begin;

delete from products
returning id;

rollback;
```

`truncate table products;` обычно быстрее для полной очистки большой таблицы, но имеет другие блокировки, поведение триггеров и правила внешних ключей. `restart identity` дополнительно сбрасывает принадлежащие таблице последовательности, а `cascade` затрагивает зависимые таблицы; эти параметры нельзя подставлять автоматически вместо `delete`.

Если удаление должно быть обратимым с точки зрения продукта, часто применяют soft delete — например, `deleted_at timestamptz`. Это не бесплатная замена физическому удалению: все запросы, уникальные ограничения, индексы, аудит и политика хранения должны учитывать удалённое состояние.

```sql
alter table products
add column deleted_at timestamptz;

update products
set deleted_at = now()
where id = 42
  and deleted_at is null
returning id, deleted_at;
```

### Практика 3. Последний товар и изменение цен

У нас осталась одна кружка. Если две сессии сначала прочитают остаток и затем независимо запишут рассчитанное значение, обе могут решить, что покупка состоялась. Совместим проверку и уменьшение остатка в одном операторе.

```sql
begin;
update shop.products
set stock = stock - 1
where id = 1 and stock >= 1
returning name, stock;
```

![Списание последней кружки и возврат остатка через RETURNING](../_png/pg-lab-03-stock.png)

В той же вкладке повторим только `UPDATE … RETURNING` без `BEGIN`. Теперь запрос возвращает ноль строк. При конкурентной записи на уровне Read Committed второй оператор дождётся завершения первого и после его фиксации заново проверит условие на обновлённой версии строки. Покупка проходит только при наличии строки в результате. Вернём начальный остаток.

```sql
rollback;
```

Для переоценки удобнее связать таблицу товаров с источником новых цен. Здесь `VALUES` играет роль небольшой таблицы из двух строк.

```sql
begin;
with prices(id, price) as (values (1, 460), (2, 270))
update shop.products p
set price = s.price
from prices s
where p.id = s.id
returning p.name, p.price;
```

![Изменение двух цен через UPDATE FROM](../_png/pg-lab-03-change.png)

Каждому товару должна соответствовать максимум одна исходная строка. При двух разных ценах для одного товара PostgreSQL не гарантирует, какую из них возьмёт. Пока транзакция открыта, можно повторить проверку позиций из главы 2. В каталоге кружка стоит 460, а в заказе осталась цена 400. Завершаем опыт.

```sql
rollback;
```

Если источник уже хранится в таблице, `INSERT … SELECT` переносит результат выборки, а `DELETE … USING` позволяет найти удаляемые строки по связи с другой таблицей. Для заказа с историей оплат часто полезнее сменить статус на `cancelled`. При мягком удалении заранее решаем, можно ли занять освободившееся уникальное имя и что делать при восстановлении старой записи.

[Изменение данных по связанным строкам](https://www.postgresql.org/docs/19/sql-update.html)

Дальше → [[#Практика 4. Отчёт по датам, окна и дерево категорий|Практика 4. Отчёт по датам, окна и дерево категорий]]

---

## Глава 4. Запросы

Здесь начинается отдельный набор примеров для глав 4 и 6. В нём у `products` есть `company` вместо `manufacturer`. Используйте для него отдельную пустую схему или базу. Для практики со схемой `shop` эти таблицы создавать не нужно.

```sql
create table products (
    id bigint generated always as identity primary key,
    product_name varchar(80) not null,
    company varchar(80) not null,
    product_count integer not null default 0 check (product_count >= 0),
    price numeric(12, 2) not null check (price >= 0),
    is_discounted boolean
);

insert into products (product_name, company, product_count, price, is_discounted)
values
    ('iPhone X', 'Apple', 3, 76000, false),
    ('iPhone 8', 'Apple', 2, 71000, true),
    ('iPhone 7', 'Apple', 5, 42000, true),
    ('Galaxy S9', 'Samsung', 2, 46000, false),
    ('Galaxy S8 Plus', 'Samsung', 1, 56000, true),
    ('Desire 12', 'HTC', 5, 28000, true),
    ('Nokia 9', 'HMD Global', 6, 38000, null);
```

### DISTINCT. Выборка уникальных значений

`distinct` удаляет повторяющиеся строки из результата. Уникальность проверяется по всей комбинации выражений после `select`, а не по каждому столбцу отдельно.

```sql
select distinct company
from products
order by company;

select distinct company, is_discounted
from products
order by company, is_discounted nulls last;
```

![DISTINCT и выбор уникальных значений в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.1.png)

PostgreSQL также поддерживает `distinct on`: он оставляет первую строку каждой группы. Какая именно строка станет первой, обязательно задают детерминированным `order by`. Выражения `distinct on` должны совпадать с первыми выражениями сортировки.

```sql
select distinct on (company)
    company,
    product_name,
    price
from products
order by company, price desc, id;
```

Здесь для каждой компании выбирается самый дорогой товар; `id` разрешает ничью цен. Без достаточного `order by` выбор строки внутри группы не определён. Обычный `distinct` полезен для результата без дублей, но не заменяет исправление ошибочного соединения, которое само породило лишние строки.

### ORDER BY. Сортировка

SQL не гарантирует порядок строк без `order by`. Сортировать можно по столбцу, выражению, псевдониму результата и нескольким критериям. `asc` используется по умолчанию, `desc` задаёт убывание; положение `null` лучше указывать явно.

```sql
select product_name, product_count, price
from products
order by product_count, id;
```

![ORDER BY и сортировка в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.2.png)

```sql
select
    product_name,
    product_count * price as stock_value
from products
order by stock_value desc, product_name, id;
```

![Сортировка по вычисляемому столбцу в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.3.png)

Выражение необязательно выводить в результирующем наборе:

```sql
select product_name, price, product_count
from products
order by price * product_count desc, id;
```

![Выражение в ORDER BY в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.6.png)

Сортировка по убыванию:

```sql
select product_name, company
from products
order by company desc, id;
```

![Сортировка по убыванию в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.4.png)

При нескольких критериях PostgreSQL сравнивает следующий критерий только для строк, равных по предыдущему:

```sql
select product_name, price, company
from products
order by company asc, product_name desc, id;
```

![Сортировка по нескольким столбцам в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.5.png)

Для воспроизводимого результата добавляйте уникальный последний критерий, обычно первичный ключ. Это особенно важно перед `limit`, `offset`, оконными функциями и `distinct on`.

### Получение диапазона строк. LIMIT и OFFSET

`limit` ограничивает число строк, а `offset` пропускает заданное число. Пагинация осмысленна только с детерминированной сортировкой.

```sql
select id, product_name, price
from products
order by product_name, id
limit 4;
```

![Оператор LIMIT в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.7.png)

```sql
select id, product_name, price
from products
order by product_name, id
limit 3 offset 2;
```

![LIMIT и OFFSET в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.8.png)

`limit all` равнозначен отсутствию ограничения. Большой `offset` дорог: сервер всё равно должен найти и отбросить предыдущие строки, а параллельные вставки и удаления могут сдвигать страницы. Для длинных лент обычно применяют keyset pagination — продолжают выборку после последнего увиденного ключа:

```sql
select id, product_name, price
from products
where (price, id) < (56000, 5)
order by price desc, id desc
limit 20;
```

Кортеж в `where` должен повторять направление и смысл сортировки; значения курсора передаёт клиент. Смешанные направления, `null` и изменяемые ключи требуют отдельной логики, поэтому нельзя механически заменять любой `offset` этим шаблоном.

### Операторы фильтрации

`in` проверяет принадлежность набору, `between` — попадание в замкнутый диапазон, `like` — соответствие строковому шаблону. Эти выражения применяются внутри `where` или `having`.

```sql
select id, product_name, company
from products
where company in ('Samsung', 'HTC', 'Huawei')
order by id;
```

![Оператор IN в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.9.png)

```sql
select id, product_name, price
from products
where price between 20000 and 50000
order by price, id;
```

![Оператор BETWEEN в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.10.png)

Обе границы `between` включаются. Для полуинтервала дат часто понятнее писать `created_at >= ... and created_at < ...`.

В `like` знак `%` означает любое число символов, а `_` — ровно один. `ilike` выполняет регистронезависимое сопоставление по правилам текущей локали.

```sql
select id, product_name
from products
where product_name like 'iPhone%'
order by id;
```

![Оператор LIKE в PostgreSQL](https://metanit.com/sql/postgresql/pics/5.11.png)

`null` означает неизвестное значение и подчиняется трёхзначной логике: сравнения `= null` и `<> null` не возвращают `true`. Проверяйте `is null`, `is not null`, а для безопасного сравнения, где два `null` считаются равными, используйте `is not distinct from`.

```sql
select id, product_name
from products
where is_discounted is null;

select id, product_name
from products
where is_discounted is distinct from true
order by id;
```

Особенно осторожно применяйте `not in` к подзапросу: один `null` в его результате может сделать условие неизвестным для всех строк. Для антисоединения надёжнее коррелированный `not exists`:

```sql
select p.id, p.product_name
from products as p
where not exists (
    select 1
    from products as other
    where other.company = p.company
      and other.is_discounted is true
)
order by p.id;
```

Этот запрос выбирает товары компаний, у которых нет ни одной модели с подтверждённой скидкой.

### Агрегатные функции

Агрегатная функция сворачивает набор строк в одно значение. Основные функции: `count`, `sum`, `avg`, `min`, `max`, `bool_and`, `bool_or`, `string_agg`. Почти все агрегаты игнорируют `null` и на пустом наборе возвращают `null`; исключение — `count`, возвращающий `0`. `count(*)` считает строки, а `count(expression)` — только строки с ненулевым результатом выражения.

```sql
select avg(price) as average_price
from products;
```

![Функция AVG в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.1.png)

```sql
select
    count(*) as row_count,
    count(is_discounted) as known_discount_count,
    count(distinct company) as company_count
from products;
```

![Функция COUNT в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.2.png)

`min` и `max` находят крайние значения, `sum` — сумму. Для пустого набора сумму при необходимости заменяют нулём через `coalesce`.

```sql
select
    min(price) as min_price,
    max(price) as max_price,
    coalesce(sum(product_count), 0) as units,
    coalesce(sum(product_count * price), 0) as stock_value
from products;
```

`filter` позволяет считать несколько условных метрик за один проход:

```sql
select
    count(*) as all_products,
    count(*) filter (where is_discounted) as discounted_products,
    avg(price) filter (where company = 'Apple') as apple_average_price
from products;
```

`bool_or` отвечает, истинно ли условие хотя бы для одной ненулевой строки, а `bool_and` — истинно ли оно для всех ненулевых строк.

```sql
select
    bool_or(is_discounted) as has_discount,
    bool_and(is_discounted) as all_known_rows_discounted
from products;
```

`string_agg` объединяет строки. Порядок внутри агрегата не гарантируется общим `order by` запроса, поэтому его задают в аргументах функции:

```sql
select string_agg(product_name, ', ' order by product_name) as product_names
from products;
```

![Функция STRING_AGG в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.4.png)

```sql
select string_agg(distinct company, ', ' order by company) as companies
from products;
```

Несколько агрегатов можно вычислять одновременно:

```sql
select
    count(*) as model_count,
    sum(product_count) as unit_count,
    min(price) as min_price,
    max(price) as max_price,
    avg(price) as average_price
from products;
```

![Несколько агрегатных функций в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.3.png)

### Группировка

`group by` разделяет входные строки на группы, после чего агрегаты вычисляются для каждой группы. В `select` можно выводить агрегаты и столбцы группировки; остальные столбцы допустимы лишь когда PostgreSQL может доказать их функциональную зависимость от сгруппированного первичного ключа.

```sql
select company, count(*) as model_count
from products
group by company
order by company;
```

![Группировка и GROUP BY в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.5.png)

```sql
select company, count(*) as model_count
from products
where price > 30000
group by company
order by model_count desc, company;
```

![GROUP BY и сортировка в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.6.png)

`where` фильтрует отдельные строки до группировки, а `having` — уже сформированные группы после неё.

```sql
select company, count(*) as model_count
from products
group by company
having count(*) > 1
order by company;
```

![HAVING в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.7.png)

```sql
select
    company,
    count(*) as model_count,
    sum(product_count) as unit_count
from products
where price * product_count > 80000
group by company
having sum(product_count) > 2
order by unit_count desc, company;
```

![Фильтрация и сортировка сгруппированных данных](https://metanit.com/sql/postgresql/pics/6.8.png)

`grouping sets` вычисляет несколько явно перечисленных вариантов группировки одним запросом. Пустой набор `()` означает общий итог. Функция `grouping` помогает отличить итоговый `null` от настоящего `null` в данных.

```sql
select
    company,
    is_discounted,
    count(*) as product_count,
    grouping(company, is_discounted) as grouping_mask
from products
group by grouping sets (
    (company, is_discounted),
    (company),
    ()
)
order by company nulls last, is_discounted nulls last;
```

На исходной странице рядом с `grouping sets` повторно использовано то же изображение `6.8.png`; здесь оно приведено один раз выше и не рассматривается как иллюстрация результата `grouping sets`.

`rollup(a, b)` создаёт иерархические наборы `(a, b)`, `(a)` и `()`, поэтому удобен для промежуточных и общих итогов.

```sql
select
    company,
    count(*) as model_count,
    sum(product_count) as unit_count
from products
group by rollup (company)
order by company nulls last;
```

![Оператор ROLLUP в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.9.png)

```sql
select
    company,
    product_count,
    count(*) as model_count,
    sum(product_count) as unit_count
from products
group by rollup (company, product_count)
order by company nulls last, product_count nulls last;
```

![ROLLUP по нескольким критериям в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.10.png)

`cube(a, b)` создаёт все комбинации: `(a, b)`, `(a)`, `(b)` и `()`. Число наборов растёт как `2^n`, поэтому много измерений может резко увеличить результат.

```sql
select
    company,
    product_name,
    sum(product_count * price) as total_value,
    grouping(company, product_name) as grouping_mask
from products
group by cube (company, product_name)
order by company nulls last, product_name nulls last;
```

![Оператор CUBE в PostgreSQL](https://metanit.com/sql/postgresql/pics/6.11.png)

![Детальные группы CUBE](https://metanit.com/sql/postgresql/pics/6.11.1.png)

![Итоги CUBE по компаниям](https://metanit.com/sql/postgresql/pics/6.11.2.png)

![Итоги CUBE по товарам](https://metanit.com/sql/postgresql/pics/6.11.3.png)

### Подзапросы

Подзапрос — `select`, вложенный в другое выражение. Он может вернуть одно значение, одну строку, столбец или таблицу. Скалярный подзапрос обязан вернуть не более одной строки: ноль строк превращается в `null`, а несколько вызывают ошибку.

Для примеров с зависимыми сущностями определим покупателей и заказы:

```sql
create table customers (
    id bigint generated always as identity primary key,
    first_name text not null
);

create table orders (
    id bigint generated always as identity primary key,
    product_id bigint not null references products (id) on delete restrict,
    customer_id bigint not null references customers (id) on delete restrict,
    created_at date not null,
    product_count integer not null default 1 check (product_count > 0),
    price numeric(12, 2) not null check (price >= 0)
);
```

```sql
select id, product_name, price
from products
where price = (
    select min(price)
    from products
)
order by id;

select id, product_name, price
from products
where price > (
    select avg(price)
    from products
)
order by price desc, id;
```

![Подзапросы в PostgreSQL](https://metanit.com/sql/postgresql/pics/7.1.png)

Коррелированный подзапрос ссылается на текущую строку внешнего запроса. Например, следующий запрос выводит товары дороже средней цены своей компании:

```sql
select
    p.id,
    p.product_name,
    p.company,
    p.price
from products as p
where p.price > (
    select avg(other.price)
    from products as other
    where other.company = p.company
)
order by p.company, p.price desc, p.id;
```

![Коррелированный подзапрос в PostgreSQL](https://metanit.com/sql/postgresql/pics/7.2.png)

![Сравнение со средним значением коррелированным подзапросом](https://metanit.com/sql/postgresql/pics/7.3.png)

Логически коррелированный подзапрос зависит от внешней строки, но не следует считать, что PostgreSQL буквально запускает его заново для каждой строки: планировщик может преобразовать запрос в соединение или выбрать иной план. Реальное выполнение проверяют через `explain (analyze, buffers)` на репрезентативных данных.

Для проверки наличия строк используйте `exists`: база может остановить поиск после первого совпадения. `not exists` безопаснее `not in`, когда подзапрос способен вернуть `null`.

```sql
select c.id, c.first_name
from customers as c
where exists (
    select 1
    from orders as o
    where o.customer_id = c.id
)
order by c.id;

select c.id, c.first_name
from customers as c
where not exists (
    select 1
    from orders as o
    where o.customer_id = c.id
)
order by c.id;
```

Подзапрос в `from` образует производную таблицу. [Начиная с PostgreSQL 16](https://www.postgresql.org/docs/16/release-16.html) псевдоним можно опустить, но с ним проще обращаться к столбцам. `lateral` разрешает такой таблице ссылаться на предыдущие элементы `from`; это удобно, например, для нескольких лучших строк на каждую группу.

```sql
select c.id, c.first_name, recent.created_at, recent.price
from customers as c
left join lateral (
    select o.created_at, o.price
    from orders as o
    where o.customer_id = c.id
    order by o.created_at desc, o.id desc
    limit 2
) as recent on true
order by c.id, recent.created_at desc nulls last;
```

### Именованные запросы и окна

CTE через `with` даёт имя промежуточному запросу. В современных версиях PostgreSQL не рекурсивный CTE обычно может быть встроен планировщиком; `materialized` принудительно вычисляет его отдельно, а `not materialized` просит встроить. Это инструмент управления планом, а не универсальная оптимизация.

```sql
with company_stats as (
    select company, avg(price) as average_price
    from products
    group by company
)
select p.product_name, p.company, p.price, s.average_price
from products as p
join company_stats as s using (company)
where p.price > s.average_price
order by p.company, p.price desc, p.id;
```

Оконная функция вычисляет значение по связанным строкам, но не сворачивает их в одну строку, как `group by`:

```sql
select
    id,
    product_name,
    company,
    price,
    avg(price) over (partition by company) as company_average_price,
    row_number() over (
        partition by company
        order by price desc, id
    ) as price_position
from products
order by company, price_position;
```

### Практика 4. Отчёт по датам, окна и дерево категорий

Упрощённый логический порядок одного блока запроса выглядит так.

1. `FROM` и `JOIN` формируют строки, `WHERE` фильтрует их.
2. `GROUP BY` собирает группы, агрегаты вычисляют итоги, `HAVING` исключает группы.
3. Оконные функции видят оставшиеся строки. Формируется результат `SELECT`, затем применяется `DISTINCT`.
4. `ORDER BY` упорядочивает результат, `OFFSET` и `LIMIT` ограничивают выдачу.

Поэтому результат `row_number()` нельзя фильтровать в `WHERE` того же блока. Сначала вычисляем его в подзапросе или CTE и применяем фильтр снаружи. Оптимизатор свободен менять физический порядок операций, сохраняя смысл запроса.

#### Доля оплаченных заказов

Отчёт за день зависит от часового пояса магазина. `AT TIME ZONE` переводит момент в местное время, `::date` оставляет дату. При отборе периода используем полуоткрытый интервал от начала дня включительно до начала следующего дня исключительно. Тогда полночь не попадёт сразу в два отчёта.

```sql
select (placed_at at time zone 'Europe/Moscow')::date as day,
       count(*) as orders,
       count(*) filter (where status = 'paid') as paid,
       round(100.0 * count(*) filter (where status = 'paid')
             / nullif(count(*), 0), 1) as paid_pct
from shop.orders
group by 1
order by 1;
```

![Доля оплаченных заказов по московской дате](../_png/pg-lab-04-dates.png)

В первый день оплачено два заказа из двух, во второй — один из двух. Множитель `100.0` сохраняет дробную часть при делении. `NULLIF(x, 0)` превращает нулевой знаменатель в `NULL`, что особенно полезно в отчёте с пустыми днями. Для вывода всех дат можно построить календарь через `generate_series` и присоединить заказы через `LEFT JOIN`. В таком случае считаем `count(o.id)`, поскольку `count(*)` учтёт и пустую строку соединения.

#### Накопительная сумма

Сначала свернём позиции до одной строки на заказ. Затем для каждого покупателя пронумеруем заказы, покажем сумму предыдущего и накопительный итог. Считаем стоимость всех оформленных заказов, включая ещё не оплаченные.

```sql
with totals as (
    select order_id, sum(amount) as total
    from shop.items group by order_id
)
select o.id, o.customer_id, t.total,
       row_number() over w as position,
       lag(t.total) over w as previous,
       sum(t.total) over w as running_total
from shop.orders o join totals t on t.order_id = o.id
window w as (partition by o.customer_id order by o.placed_at, o.id
             rows between unbounded preceding and current row)
order by o.customer_id, o.placed_at, o.id;
```

![Окно по покупателю с номером заказа, предыдущей и накопленной суммой](../_png/pg-lab-04-window.png)

У Анны суммы нарастают от 1000 до 1250 и 1350. У Олега счёт начинается заново с 800. У заказов 102 и 103 совпадает время, поэтому добавляем `id` для однозначного порядка.

- `PARTITION BY` задаёт независимые группы. `ORDER BY` внутри окна определяет порядок расчёта, а внешняя сортировка — порядок выдачи.
- `ROWS` задаёт рамку по позициям строк. При `RANGE` с границей `CURRENT ROW` вместе учитываются равные значения сортировки. Оставьте в оконной сортировке только `placed_at` и сравните оба варианта. С `RANGE` у заказов 102 и 103 сразу получится 1350.
- `ROW_NUMBER` выдаёт разные номера. Для цен 500, 500, 400 при сортировке по убыванию `RANK` даст 1, 1, 3, а `DENSE_RANK` — 1, 1, 2.
- `LAG` и `LEAD` читают соседние строки. `LAST_VALUE` зависит от рамки. Для последнего значения всей группы указываем `ROWS BETWEEN UNBOUNDED PRECEDING AND UNBOUNDED FOLLOWING`.

#### Рекурсивный CTE

Для дерева удобно хранить идентификатор родителя. Обычное самосоединение находит родителя за один шаг. Рекурсивный запрос повторяет шаг, пока есть дочерние элементы. Здесь набор категорий живёт только внутри запроса.

```sql
with recursive categories(id, parent_id, title) as (
    values (1, null::int, 'Каталог'), (2, 1, 'Посуда'),
           (3, 2, 'Кружки'), (4, 1, 'Чай')
), tree as (
    select id, title as path from categories where parent_id is null
    union all
    select c.id, t.path || ' / ' || c.title
    from tree t join categories c on c.parent_id = t.id
)
cycle id set is_cycle using visited
select id, path from tree where not is_cycle order by id;
```

![Пути от корня каталога до дочерних категорий](../_png/pg-lab-04-tree.png)

Первая ветвь находит корень, вторая дописывает название дочерней категории. `CYCLE` отслеживает повторение идентификатора на текущем пути, а внешний фильтр убирает строку, замыкающую цикл. Для проверки полного дерева отдельно ищут недостижимые из корня узлы.

[Оконные функции](https://www.postgresql.org/docs/19/functions-window.html) · [Рекурсивные запросы](https://www.postgresql.org/docs/19/queries-with.html)

Дальше → [[#Практика 5. Характеристики, диапазоны и текстовый поиск|Практика 5. Характеристики, диапазоны и текстовый поиск]]

---

## Глава 5. Специальные и пользовательские типы

### Массивы

PostgreSQL позволяет хранить в одном столбце массив значений одного типа. Тип обозначается квадратными скобками: `text[]`, `integer[]`. Индексация массива по умолчанию начинается с `1`, хотя PostgreSQL технически допускает другие нижние границы.

```sql
create table posts (
    id bigint generated always as identity primary key,
    title text not null,
    body text not null,
    tags text[] not null default '{}'
);

insert into posts (title, body, tags)
values (
    'PostgreSQL arrays',
    'Short article text',
    array['sql', 'postgres', 'database', 'plpgsql']
);
```

![Массивы в PostgreSQL](https://metanit.com/sql/postgresql/pics/4.1.png)

Можно извлечь элемент или срез. В срезе обе границы включаются:

```sql
select tags, tags[1], tags[1:3]
from posts
where id = 1;
```

![Чтение массива в PostgreSQL](https://metanit.com/sql/postgresql/pics/4.2.png)

Массив обновляется целиком либо по индексу:

```sql
update posts
set tags = array['sql', 'postgres', 'database']
where id = 1;

update posts
set tags[2] = 'postgresql'
where id = 1;
```

![Обновление массива в PostgreSQL](https://metanit.com/sql/postgresql/pics/4.3.png)

Операторы `@>` и `<@` проверяют включение массивов, `&&` — пересечение, `= any(array)` — присутствие значения. `unnest` превращает элементы массива в строки.

```sql
select id, title
from posts
where tags @> array['postgres']
order by id;

select p.id, p.title, tag
from posts as p
cross join lateral unnest(p.tags) as tag
order by p.id, tag;
```

Для поиска по массивам можно создать GIN-индекс:

```sql
create index posts_tags_gin_idx
on posts using gin (tags);
```

Массив удобен для небольшого атомарного списка, который обычно читается и изменяется вместе с владельцем. Если элементы имеют собственные атрибуты, ссылки, права, часто обновляются отдельно или требуют строгой уникальности между строками, нормализованная дочерняя таблица обычно проще. Размерность массива в объявлении вроде `integer[3]` не обеспечивает фиксированную длину без отдельного `check`.

### Перечисления enum

Enum задаёт закрытый упорядоченный набор строковых меток. Столбец такого типа принимает только объявленные значения; регистр имеет значение.

```sql
create type request_state as enum (
    'created',
    'approved',
    'finished'
);

create table requests (
    id bigint generated always as identity primary key,
    title text not null,
    status request_state not null default 'created'
);

insert into requests (title, status)
values ('Request 1', 'created');

update requests
set status = 'approved'
where id = 1;
```

![Перечисления в PostgreSQL](https://metanit.com/sql/postgresql/pics/4.4.png)

Новую метку можно добавить и при необходимости расположить относительно существующей:

```sql
alter type request_state
add value 'blocked' after 'approved';
```

Переименовать метку можно через `alter type ... rename value`. Удаление или произвольное переупорядочивание меток не является простым изменением: обычно создают новый тип, преобразуют столбцы и удаляют старый тип после проверки зависимостей.

```sql
create type request_state_v2 as enum (
    'created',
    'approved',
    'done'
);

alter table requests
alter column status drop default;

alter table requests
alter column status type request_state_v2
using status::text::request_state_v2;

alter table requests
alter column status set default 'created';

drop type request_state;
```

Преимущество enum — строгая доменная проверка в самой БД. Цена — более тяжёлые миграции и связь всех использующих столбцов с одним типом. Для часто меняющегося справочника с дополнительными атрибутами лучше отдельная таблица и внешний ключ; для простого ограничения иногда достаточно `text` с `check`.

### Практика 5. Характеристики, диапазоны и текстовый поиск

#### Как выбрать тип данных

Если у каждого товара есть цена и по ней сортируют каталог, задаём отдельный числовой столбец. Если характеристика ссылается на справочник, выделяем таблицу с внешним ключом. Для небольшого набора однородных значений подойдёт массив. Редкие свойства, которые у разных категорий устроены по-разному, удобно собрать в `jsonb`.

В PostgreSQL составной тип представляет запись с именованными полями. При создании таблицы сервер автоматически создаёт такой тип для её строки. Домен с помощью `CREATE DOMAIN` позволяет повторно использовать базовый тип с общими проверками, например положительную денежную величину. Для короткого неизменного перечня удобен `ENUM`, для набора значений одного столбца — `CHECK`, а для пополняемого списка с переводами и описаниями — справочник.

#### Три состояния JSON

```sql
select name, attrs ? 'color' as has_key,
       jsonb_typeof(attrs -> 'color') as json_type,
       coalesce(attrs ->> 'color', 'нет цвета') as color,
       attrs @> '{"color":"blue"}' as is_blue
from shop.products
order by id;
```

![Сравнение отсутствующего ключа color, JSON null и заданной строки](../_png/pg-lab-05-json.png)

У кружки ключ есть и содержит строку. У чая ключа нет, поэтому тип значения — SQL `NULL`, который pgAdmin показывает как `[null]`. У сита ключ есть и содержит JSON `null`. Извлечение текста через `->>` в последних двух случаях даёт SQL `NULL`. Если они различаются по смыслу, проверяем наличие ключа с помощью `?` до применения `COALESCE`.

Оператор `->` сохраняет JSON, `@>` проверяет включение фрагмента. Под частые запросы включения для большой таблицы подойдёт GIN по `attrs`. Для равенства по одному текстовому полю полезно рассмотреть B-tree по выражению `(attrs ->> 'color')`. Критичные свойства со строгими правилами стоит вынести в колонки.

#### Бронирования и диапазоны

Интервал `[10:00, 11:00)` включает начало и исключает конец. Если одно бронирование заканчивается в 11 часов, с этого момента можно принять следующее. Проверим пересечение с заявкой от 10:30 до 11:00.

```sql
with slots(room, period) as (
    values (1, tsrange('2026-03-01 10:00', '2026-03-01 11:00')),
           (2, tsrange('2026-03-01 11:00', '2026-03-01 12:00'))
)
select room, lower(period) as starts_at, upper(period) as ends_at,
       period && tsrange('2026-03-01 10:30', '2026-03-01 11:00') as overlaps
from slots order by room;
```

![Оператор пересечения отмечает только первую комнату](../_png/pg-lab-05-range.png)

Для таких правил есть ограничение исключения. На таблице бронирований с обязательными `room` и `period` выражение `EXCLUDE USING gist (room WITH =, period WITH &&)` запрещает пересечение только у одной и той же комнаты. Для сравнения обычных целых номеров через GiST обычно подключают расширение `btree_gist`. Ограничение проверяется и при одновременных вставках. Для временных моментов с часовыми поясами используют `tstzrange`.

#### Поиск по словоформам

Для поиска подстроки подходит `ILIKE`, для поиска похожих написаний — расширение `pg_trgm`. Полнотекстовый поиск разбивает документ на лексемы с учётом языка. Проверим, какие товары найдутся по слову «кружки».

```sql
with catalog as (
    select * from (values (1, 'Стеклянная кружка'),
                          (2, 'Набор кружек'),
                          (3, 'Листовой чай')) as v(id, title)
)
select title, to_tsvector('russian', title) as lexemes,
       to_tsvector('russian', title) @@ plainto_tsquery('russian', 'кружки') as found
from catalog
order by id;
```

![По слову кружки найдена кружка, а у формы кружек другая лексема](../_png/pg-lab-05-fts.png)

На стенде у «кружка» и «кружки» получилась общая лексема `кружк`, а «кружек» осталось отдельной лексемой. Вторая строка не совпала. Нормализация слов по правилам языка не гарантирует совпадения всех форм. При настройке поиска полезно проверять примеры из своего каталога.

`to_tsvector` строит представление документа, `plainto_tsquery` преобразует ввод в запрос, `@@` проверяет совпадение. Конфигурация поиска должна соответствовать языку каталога. Для регулярного поиска по многим документам индексируют вектор через GIN.

[JSON](https://www.postgresql.org/docs/19/datatype-json.html) · [Диапазоны](https://www.postgresql.org/docs/19/rangetypes.html) · [Полнотекстовый поиск](https://www.postgresql.org/docs/19/textsearch.html)

Дальше → [[#Практика 6. Почему после JOIN выросла выручка|Практика 6. Почему после JOIN выросла выручка]]

---

## Глава 6. Соединение таблиц

Примеры используют определённые выше таблицы покупателей, товаров и заказов. В реальной схеме таблицы связываются внешними ключами; псевдонимы делают запросы короче и снимают неоднозначность одинаковых имён столбцов.

### Неявное соединение таблиц

Исторический синтаксис перечисляет таблицы через запятую. Без условия он создаёт декартово произведение: каждая строка первой таблицы соединяется с каждой строкой второй.

```sql
select o.id as order_id, c.id as customer_id
from orders as o, customers as c;
```

![Неявное соединение без условия в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.1.png)

Условие в `where` превращает произведение в эквисоединение:

```sql
select o.id, o.created_at, c.first_name
from orders as o, customers as c
where o.customer_id = c.id
order by o.id;
```

![Неявное соединение таблиц с условием](https://metanit.com/sql/postgresql/pics/8.2.png)

Для трёх таблиц понадобятся две связи:

```sql
select c.first_name, p.product_name, o.created_at
from orders as o, customers as c, products as p
where o.customer_id = c.id
  and o.product_id = p.id
order by o.id;
```

![Неявное соединение трёх таблиц](https://metanit.com/sql/postgresql/pics/8.3.png)

Этот синтаксис полезно уметь читать, но в новом коде используйте явный `join ... on`: он отделяет условия связи от фильтров и снижает риск забыть одно условие. Если декартово произведение действительно нужно, намерение лучше выразить через `cross join`.

### INNER JOIN

`join` и `inner join` эквивалентны. В результат попадают только пары строк, удовлетворяющие условию `on`.

```sql
select o.created_at, o.product_count, p.product_name
from orders as o
join products as p on p.id = o.product_id
order by o.id;
```

![JOIN ON в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.4.png)

Соединения можно строить цепочкой:

```sql
select o.created_at, c.first_name, p.product_name
from orders as o
join products as p on p.id = o.product_id
join customers as c on c.id = o.customer_id
order by o.created_at, o.id;
```

![Соединение нескольких таблиц в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.5.png)

Условие связи обычно находится в `on`, а фильтр итоговых строк — в `where`. Для `inner join` планировщик часто может перенести равносильный предикат, но такое разделение лучше показывает намерение:

```sql
select o.created_at, c.first_name, p.product_name
from orders as o
join products as p on p.id = o.product_id
join customers as c on c.id = o.customer_id
where p.price > 45000
order by c.first_name, o.id;
```

Если обе стороны связи не уникальны по ключу соединения, строки могут размножаться. Это нормальная семантика соединения; прежде чем добавлять `distinct`, проверьте кардинальность и ключи.

### OUTER JOIN и CROSS JOIN

Внешнее соединение сохраняет несовпавшие строки: `left join` — из левой таблицы, `right join` — из правой, `full join` — из обеих. Недостающие столбцы другой стороны получают `null`. Слово `outer` необязательно.

```sql
select c.id, c.first_name, o.id as order_id, o.created_at
from customers as c
left join orders as o on o.customer_id = c.id
order by c.id, o.id;
```

![Левое внешнее соединение в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.6.png)

`inner join` исключит покупателя без заказов, а `left join` сохранит его:

```sql
select c.id, c.first_name, o.id as order_id
from customers as c
join orders as o on o.customer_id = c.id
order by c.id, o.id;

select c.id, c.first_name, o.id as order_id
from customers as c
left join orders as o on o.customer_id = c.id
order by c.id, o.id;
```

![Сравнение INNER JOIN и LEFT JOIN](https://metanit.com/sql/postgresql/pics/8.7.png)

`right join` логически симметричен `left join`; на практике запрос часто легче читать, если поменять таблицы местами и использовать `left join`.

```sql
select c.first_name, o.created_at, o.product_count
from orders as o
right join customers as c on o.customer_id = c.id
order by c.id, o.id;
```

![Правое внешнее соединение в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.8.png)

`full join` сохраняет несовпавшие строки обеих сторон:

```sql
select c.id as customer_id, o.id as order_id
from customers as c
full join orders as o on o.customer_id = c.id
order by customer_id nulls last, order_id nulls last;
```

Можно соединять несколько таблиц:

```sql
select c.first_name, o.created_at, p.product_name, p.company
from orders as o
left join customers as c on c.id = o.customer_id
left join products as p on p.id = o.product_id
order by o.id;
```

![Цепочка LEFT JOIN в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.9.png)

Размещение фильтра критично для внешнего соединения. Предикат правой таблицы в `where` удаляет строки с `null` и фактически превращает соответствующую часть `left join` во внутреннюю. Если нужно сохранить все строки слева и присоединить только подходящие строки справа, условие размещают в `on`:

```sql
select c.id, c.first_name, o.id as order_id
from customers as c
left join orders as o
    on o.customer_id = c.id
   and o.price > 55000
order by c.id, o.id;
```

![LEFT JOIN с фильтрацией и сортировкой](https://metanit.com/sql/postgresql/pics/8.10.png)

Покупателей без заказов можно найти антисоединением. Проверять лучше ненулевой ключ правой таблицы:

```sql
select c.id, c.first_name
from customers as c
left join orders as o on o.customer_id = c.id
where o.id is null
order by c.id;
```

Часто ещё яснее эквивалентный `not exists`.

`cross join` явно создаёт декартово произведение и не принимает `on`:

```sql
select o.id as order_id, c.id as customer_id
from orders as o
cross join customers as c
order by o.id, c.id;
```

![CROSS JOIN в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.11.png)

Он полезен для генерации всех комбинаций, календарных сеток и параметров, но результат имеет произведение размеров входов и может быстро стать огромным. `full join` нужен, когда требуется сохранить несовпавшие строки обеих сторон; для заполнения общего ключа в таком результате часто применяют `coalesce(left_id, right_id)`.

### Группировка в соединениях

Соединение сначала формирует набор строк, затем `group by` агрегирует его. Внутреннее соединение показывает только покупателей с заказами:

```sql
select c.id, c.first_name, count(o.id) as order_count
from customers as c
join orders as o on o.customer_id = c.id
group by c.id, c.first_name
order by c.id;
```

![Группировка в INNER JOIN](https://metanit.com/sql/postgresql/pics/8.12.png)

Левое соединение сохраняет покупателей без заказов. Здесь важно считать `o.id`, а не `*`: для покупателя без заказов соединение всё равно создаёт одну строку, но `o.id` в ней равен `null`, поэтому `count(o.id)` даст `0`.

```sql
select c.id, c.first_name, count(o.id) as order_count
from customers as c
left join orders as o on o.customer_id = c.id
group by c.id, c.first_name
order by c.id;
```

![Группировка в LEFT JOIN](https://metanit.com/sql/postgresql/pics/8.13.png)

Сумма по отсутствующим строкам равна `null`, поэтому для нуля применяют `coalesce`:

```sql
select
    p.id,
    p.product_name,
    p.company,
    coalesce(sum(o.product_count * o.price), 0) as order_total
from products as p
left join orders as o on o.product_id = p.id
group by p.id, p.product_name, p.company
order by p.id;
```

![GROUP BY и JOIN в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.14.png)

Если нужно агрегировать несколько независимых связей «один ко многим», прямое соединение обеих дочерних таблиц способно перемножить строки и завысить суммы. В таком случае сначала агрегируйте каждую дочернюю таблицу отдельно, затем присоединяйте готовые итоги.

### Объединение множеств. UNION

`union` располагает результаты запросов друг под другом, а не рядом, как `join`. Все ветви должны возвращать одинаковое число столбцов с совместимыми типами. Имена результата берутся из первой ветви.

Для примеров операций над множествами создадим отдельные таблицы клиентов и сотрудников банка:

```sql
create table bank_customers (
    id bigint generated always as identity primary key,
    first_name text not null,
    last_name text not null,
    account_sum numeric(12, 2) not null default 0
);

create table employees (
    id bigint generated always as identity primary key,
    first_name text not null,
    last_name text not null
);

insert into bank_customers (first_name, last_name, account_sum)
values
    ('Tom', 'Smith', 2000),
    ('Sam', 'Brown', 3000),
    ('Paul', 'Ins', 4200),
    ('Mark', 'Adams', 2500);

insert into employees (first_name, last_name)
values
    ('Homer', 'Simpson'),
    ('Tom', 'Smith'),
    ('Mark', 'Adams'),
    ('Nick', 'Svensson');
```

```sql
select first_name, last_name
from bank_customers
union
select first_name, last_name
from employees
order by first_name, last_name;
```

![Объединение выборок оператором UNION](https://metanit.com/sql/postgresql/pics/8.15.png)

`union` удаляет дубли, что требует дополнительной работы. `union all` сохраняет их и обычно быстрее; используйте его по умолчанию, если дедупликация не является частью требования.

```sql
select first_name, last_name
from bank_customers
union all
select first_name, last_name
from employees
order by first_name, last_name;
```

![Оператор UNION ALL в PostgreSQL](https://metanit.com/sql/postgresql/pics/8.17.png)

Общий `order by` пишется после последней ветви и обращается к именам или номерам столбцов итогового набора:

```sql
select first_name || ' ' || last_name as full_name
from bank_customers
union
select first_name || ' ' || last_name as full_name
from employees
order by full_name;
```

![Сортировка результата UNION](https://metanit.com/sql/postgresql/pics/8.16.png)

Ветви могут читать одну таблицу, но взаимоисключающие условия часто проще выразить одним `case`:

```sql
select
    first_name,
    last_name,
    case
        when account_sum < 3000 then account_sum * 1.1
        else account_sum * 1.3
    end as total_sum
from bank_customers
order by first_name, last_name;
```

![Объединение выборок одной таблицы](https://metanit.com/sql/postgresql/pics/8.18.png)

Если типы неоднозначны, приводите их явно. `limit` или локальная сортировка отдельной ветви требуют скобок; итоговый порядок всё равно задаётся внешним `order by`.

### Разность множеств. EXCEPT

`except` возвращает строки первой выборки, которых нет во второй, и удаляет дубли. Число столбцов и их типы должны быть совместимы, как у `union`.

```sql
select first_name, last_name
from bank_customers
except
select first_name, last_name
from employees
order by first_name, last_name;
```

![Разность множеств через EXCEPT](https://metanit.com/sql/postgresql/pics/8.19.png)

Порядок операндов важен:

```sql
select first_name, last_name
from employees
except
select first_name, last_name
from bank_customers
order by first_name, last_name;
```

![Обратная разность множеств через EXCEPT](https://metanit.com/sql/postgresql/pics/8.20.png)

`except all` учитывает кратность: если строка встречается слева `m` раз, а справа `n` раз, результат содержит `max(m - n, 0)` копий. Обычный `except` возвращает каждую оставшуюся строку один раз.

```sql
select value
from (values (1), (1), (2)) as left_values (value)
except all
select value
from (values (1)) as right_values (value);
```

Для антисоединения таблиц по ключу часто понятнее `not exists`, особенно если нужно вернуть дополнительные столбцы левой таблицы. В отличие от `not in`, `except` имеет собственную семантику множеств и сопоставляет `null` при дедупликации как одинаковые значения.

### Пересечение множеств. INTERSECT

`intersect` возвращает строки, присутствующие в обеих выборках, и удаляет дубли.

```sql
select first_name, last_name
from employees
intersect
select first_name, last_name
from bank_customers
order by first_name, last_name;
```

![Пересечение множеств через INTERSECT](https://metanit.com/sql/postgresql/pics/8.21.png)

`intersect all` сохраняет минимальную кратность строки в двух наборах: `min(m, n)` копий. Как и другие операции над множествами, он требует одинакового количества совместимых по типу столбцов.

```sql
select value
from (values (1), (1), (2)) as first_values (value)
intersect all
select value
from (values (1), (1), (1), (3)) as second_values (value);
```

У `intersect` приоритет выше, чем у `union` и `except`. В сложной цепочке используйте скобки, чтобы порядок вычисления был очевиден. Финальный `order by` относится ко всему составному запросу.

### Практика 6. Почему после JOIN выросла выручка

Возьмём заказ 101. Три позиции в сумме стоят 1000, покупатель совершил два платежа по 500. Попробуем вывести обе суммы в одной строке. `USING (order_id)` означает равенство одноимённых ключей с обеих сторон. В результате остаётся один общий столбец ключа.

```sql
select order_id, count(*) as pairs, sum(i.amount) as items_sum,
       sum(p.amount) as payments_sum, sum(distinct p.amount) as distinct_sum
from shop.items i join shop.payments p using (order_id)
where order_id = 101
group by order_id;
```

![Ошибочные суммы после соединения позиций и платежей по одному заказу](../_png/pg-lab-06-wrong.png)

Получилось шесть пар. Каждая позиция встретилась два раза, а каждый платёж три раза. Поэтому стоимость выросла до 2000, платежи — до 3000. `SUM(DISTINCT p.amount)` оставляет только 500, потому что у двух разных платежей совпали суммы.

**Исправление.** Сначала приводим обе стороны к одной строке на заказ. В отчёте хотим видеть и неоплаченные позиции, поэтому присоединяем платежи слева.

```sql
with goods as (
    select order_id, sum(amount) as billed from shop.items group by order_id
), paid as (
    select order_id, sum(amount) as received from shop.payments group by order_id
)
select order_id, billed, coalesce(received, 0) as received,
       billed - coalesce(received, 0) as balance
from goods left join paid using (order_id)
order by order_id;
```

![Сверка начислений и платежей после раздельной агрегации](../_png/pg-lab-06-totals.png)

Остаток к оплате есть только у заказа 103 и равен 100. Отчёт начинается с позиций, поэтому заказ без позиций в него не попадёт. Если должны отображаться вообще все заказы, начинаем с `shop.orders` и дважды используем `LEFT JOIN`.

Когда достаточно проверить факт оплаты, берём `EXISTS`. Такая проверка сохраняет строку заказа один раз независимо от количества оплат. `NOT EXISTS` находит заказы без платежей. Эти операции называют полусоединением и антисоединением.

Дальше → [[#Практика 7. Отмена заказа и устаревший отчёт|Практика 7. Отмена заказа и устаревший отчёт]]

---

## Глава 7. Представления

У отчёта о продажах есть два разных требования. Кассиру важно сразу увидеть отмену, а руководителю часто достаточно итогов на начало рабочего дня. В первом случае пригодится обычное представление, во втором можно заранее сохранить дорогой результат.

| Объект | Что сохраняется | Когда меняется результат |
|---|---|---|
| CTE | Имя части одного запроса | В пределах выполнения запроса |
| `VIEW` | Определение запроса | При чтении с учётом видимости данных в транзакции |
| `TEMP TABLE` | Строки в таблице сеанса | При явной записи, до конца сеанса или указанной границы транзакции |
| `MATERIALIZED VIEW` | Определение и вычисленные строки | При заполнении и `REFRESH` |

### Практика 7. Отмена заказа и устаревший отчёт

Для опыта нужны данные из [[#Практика 2. Магазин и его ограничения|главы 2]]. Выручкой в этом примере считаем сумму позиций заказов в статусе `paid`. Денежные поступления по платежам могут отличаться, например когда после отмены ещё ждём возврата. Создадим два отчёта с одной формулой.

```sql
create view shop.sales as
select o.id as order_id, sum(i.amount) as total
from shop.orders o join shop.items i on i.order_id = o.id
where o.status = 'paid'
group by o.id;

create materialized view shop.sales_snapshot as
select * from shop.sales;

create unique index sales_snapshot_id on shop.sales_snapshot (order_id);
```

Обновляем узлы **Schemas → shop → Views** и **Materialized Views**. Выбираем `sales_snapshot` и открываем вкладку **SQL**. Она показывает определение объекта и созданный для него уникальный индекс.

![Представления sales и sales_snapshot в дереве pgAdmin и вкладка SQL](../_png/pg-lab-07-tree.png)

Отменим заказ 102 на сумму 250 внутри открытой транзакции. Все следующие шаги выполняем в одной вкладке.

```sql
begin;
update shop.orders set status = 'cancelled' where id = 102;

select 'view' as source, sum(total) as revenue from shop.sales
union all
select 'snapshot', sum(total) from shop.sales_snapshot;
```

![Обычное представление уже показывает 1800, сохранённый результат ещё содержит 2050](../_png/pg-lab-07-stale.png)

Обычное представление видит изменение своей транзакции. Материализованное сохраняет старые строки, пока не запустим пересчёт.

```sql
refresh materialized view concurrently shop.sales_snapshot;

select 'view' as source, sum(total) as revenue from shop.sales
union all
select 'snapshot', sum(total) from shop.sales_snapshot;
```

![После REFRESH оба отчёта показывают 1800](../_png/pg-lab-07-refresh.png)

Обычный `REFRESH` может заблокировать чтение отчёта. Вариант `CONCURRENTLY` оставляет его доступным для чтения. Для этого нужны уже заполненное представление и уникальный индекс по обычным столбцам без условия `WHERE`, охватывающий все строки. Это всё ещё повторное выполнение запроса. Для одного представления возможен только один пересчёт одновременно.

Отменяем изменение статуса и обновление снимка. Оба отчёта снова покажут 2050.

```sql
rollback;
```

Простое представление над одной таблицей при выполнении условий PostgreSQL может поддерживать запись. `WITH CHECK OPTION` не позволит через него изменить строку так, что она перестанет удовлетворять фильтру. Наш `sales` содержит агрегат и группировку и автоматически не обновляется через DML. Меняем исходные таблицы.

[VIEW](https://www.postgresql.org/docs/19/sql-createview.html) · [REFRESH MATERIALIZED VIEW](https://www.postgresql.org/docs/19/sql-refreshmaterializedview.html)

Дальше → [[#Практика 8. Две сессии и одна строка|Практика 8. Две сессии и одна строка]]

---

## Глава 8. Транзакции и конкурентный доступ

### Транзакции и точки сохранения

Без явного `begin` каждый SQL-оператор выполняется в собственной неявной транзакции. Явная транзакция объединяет связанные изменения по принципу «всё или ничего». Точка сохранения позволяет отменить только часть работы; это особенно полезно, потому что после ошибки PostgreSQL считает транзакцию прерванной до `rollback` или `rollback to savepoint`.

Последовательности стоят отдельно от обычного отката: значение, выданное `nextval`, не возвращается при `rollback`, поэтому у `identity` допустимы пропуски. Они обеспечивают уникальные номера, но не непрерывную юридическую нумерацию.

```sql
begin;

update app.orders
set status = 'processing'
where order_id = 10;

savepoint before_optional_note;

insert into app.order_notes (order_id, note)
values (10, 'started by worker');

rollback to savepoint before_optional_note;
commit;
```

### Уровни изоляции и повтор операций

В PostgreSQL `read uncommitted` ведёт себя как `read committed`. При `read committed` каждый оператор получает новый снимок на начало оператора; два `select` в одной транзакции могут увидеть разные зафиксированные данные. `repeatable read` использует один снимок на транзакцию и в PostgreSQL не допускает фантомных чтений, но конфликтующие изменения могут закончиться ошибкой сериализации. `serializable` добавляет Serializable Snapshot Isolation и гарантирует результат, эквивалентный некоторому последовательному выполнению, ценой возможного отката.

Приложение должно повторять целую транзакцию при SQLSTATE `40001` (`serialization_failure`) и обычно при `40P01` (`deadlock_detected`): заново читать данные и повторять бизнес-решение, а не только последний запрос. Число попыток ограничивают, между ними используют экспоненциальную задержку со случайным разбросом, а необратимые внешние эффекты выносят за повторяемую секцию или защищают идемпотентностью.

```sql
begin transaction isolation level serializable;

select balance
from app.accounts
where account_id = 10;

update app.accounts
set balance = balance - 100
where account_id = 10;

commit;
```

### MVCC, VACUUM и ANALYZE

MVCC даёт запросу снимок видимых версий строк: обычное чтение не блокирует обычную запись, а запись не блокирует обычное чтение. `update` и `delete` оставляют старые версии, пока они потенциально видимы активным транзакциям. Такие dead tuples занимают место; долгие транзакции и забытые idle-in-transaction сессии удерживают старые снимки и мешают очистке.

Autovacuum освобождает версии для повторного использования, поддерживает visibility map и предотвращает переполнение идентификаторов транзакций; `analyze` обновляет статистику планировщика. Его обычно настраивают для особенно активно изменяемых таблиц, а не отключают. Обычный `vacuum` работает параллельно с большинством операций, тогда как `vacuum full` переписывает таблицу и требует сильной блокировки.

```sql
select relname, n_live_tup, n_dead_tup, last_autovacuum, last_autoanalyze
from pg_stat_user_tables
order by n_dead_tup desc;

vacuum (analyze, verbose) app.orders;
```

### Блокировки строк и очереди

`select ... for update` блокирует выбранные строки для конкурирующих изменений, а `for no key update` — более слабый режим, подходящий, когда ключевые значения не меняются. `nowait` сразу возвращает ошибку вместо ожидания. Захватывайте строки в устойчивом порядке и держите транзакции короткими, чтобы уменьшить ожидания и вероятность взаимной блокировки.

`skip locked` пропускает уже захваченные строки и потому даёт несогласованный срез. Это плохой выбор для обычных пользовательских выборок, но полезный шаблон для нескольких обработчиков очереди. Блокировка живёт до завершения транзакции, поэтому получение задания и перевод его в состояние обработки должны быть одной короткой транзакцией.

```sql
begin;

with next_job as (
    select job_id
    from app.jobs
    where status = 'ready'
    order by job_id
    for update skip locked
    limit 1
)
update app.jobs as job
set status = 'running', started_at = clock_timestamp()
from next_job
where job.job_id = next_job.job_id
returning job.*;

commit;

select account_id
from app.accounts
where account_id = 10
for update nowait;
```

### Практика 8. Две сессии и одна строка

Откроем два Query Tool у одной `pg_lab`. В каждой вкладке можно выполнить `select pg_backend_pid()` и проверить, что номера процессов различаются. Оставим включённым автоматическое подтверждение отдельных операторов.

**Вкладка A.** Открываем транзакцию и удерживаем блокировку первой строки. Вкладку оставляем открытой.

```sql
begin;
select id, name, stock from shop.products where id = 1 for update;
```

![Вкладка A захватила строку кружки до завершения транзакции](../_png/pg-lab-08-lock.png)

**Вкладка B.** Обычный `SELECT` увидит доступную версию товара. Попробуем получить блокировку той же строки без ожидания.

```sql
select id, name, stock
from shop.products
where id = 1
for update nowait;
```

![Ожидаемая ошибка NOWAIT с SQLSTATE 55P03 в Messages](../_png/pg-lab-08-busy.png)

Ошибка `55P03` ожидаема. При включённом Auto commit в B можно сразу выполнить следующий запрос. Если открыли в B явную транзакцию, после ошибки сначала выполните там `ROLLBACK`. Вкладку A пока не трогаем.

```sql
select id, name, stock
from shop.products
order by id
for update skip locked;
```

![Вкладка B видит чай и сито, занятая кружка пропущена](../_png/pg-lab-08-skip.png)

`SKIP LOCKED` удобен, когда несколько исполнителей разбирают очередь и каждый может взять любое свободное задание. Для проверки полного остатка на складе такой результат вводит в заблуждение.

**Завершение.** В A выполняем следующий блок. После этого повторяем в B запрос с `NOWAIT`. Он вернёт кружку.

```sql
rollback;
```

### Что именно защищает изоляция

| Ситуация | Что происходит | Способ проверки или защиты |
|---|---|---|
| Неповторяемое чтение | В Read Committed два чтения одной строки разделены чужим `COMMIT` и дают разные значения | Сравнить с Repeatable Read |
| Фантом | При повторной выборке по условию появляется новая подходящая строка | В PostgreSQL Repeatable Read сохраняет снимок |
| Потерянное обновление | Две сессии записывают результат, вычисленный от одного исходного остатка | Условный `UPDATE` из главы 3 или блокировка перед чтением |
| Перекос записи, write skew | Два дежурных видят двоих на смене, каждый снимает только себя | При Serializable одна из конфликтующих транзакций может быть отменена, её повторяют целиком |
| Взаимоблокировка | A держит товар 1 и ждёт 2, B держит 2 и ждёт 1 | PostgreSQL прервёт одну транзакцию. Захватываем строки в общем порядке |

`FOR UPDATE` блокирует найденные строки. Например, между проверкой товаров производителя и обновлением по тому же фильтру в Read Committed может появиться новый подходящий товар. Если операция должна затрагивать только проверенные позиции, фиксируем набор их идентификаторов.

[Изоляция](https://www.postgresql.org/docs/19/transaction-iso.html) · [Блокировки](https://www.postgresql.org/docs/19/explicit-locking.html)

Дальше → [[#Практика 9. Сумма, отмена и лишнее обновление|Практика 9. Сумма, отмена и лишнее обновление]]

---

## Глава 9. Функции, процедуры и триггеры

### Практика 9. Сумма, отмена и лишнее обновление

#### Функция внутри запроса

Функцию можно вызвать в выражении или использовать как источник строк. Здесь результат — одно число. `STABLE` сообщает, что функция читает данные и при одинаковом аргументе в пределах одного оператора возвращает один результат. Между операторами состав заказа может измениться.

```sql
create function shop.order_total(p_id int)
returns numeric language sql stable
return (select coalesce(sum(amount), 0)
        from shop.items where order_id = p_id);

select id, shop.order_total(id) as total
from shop.orders order by id;
```

![SQL-функция возвращает стоимость каждого заказа](../_png/pg-lab-09-function.png)

Для неизвестного номера результат тоже будет равен нулю вследствие `COALESCE`. Если требуется отличать отсутствие заказа, сначала проверяем его существование. Для отчёта по тысячам заказов сравним план с единой группировкой из главы 6.

#### Процедура по явному вызову

Создадим процедуру с одним действием на SQL. В этом учебном опыте отменять можно только новый заказ без платежей. `BEGIN ATOMIC … END` задаёт тело процедуры. Внешней транзакцией управляем отдельно.

```sql
create procedure shop.cancel_unpaid(p_id int)
language sql
begin atomic
    update shop.orders set status = 'cancelled'
    where id = p_id and status = 'new'
      and not exists (select 1 from shop.payments where order_id = p_id);
end;
```

Выполняем вызов и проверку в одной вкладке.

```sql
begin;
call shop.cancel_unpaid(103);
select id, status from shop.orders order by id;
```

![CALL меняет статус нового неоплаченного заказа 103 на cancelled](../_png/pg-lab-09-call.png)

При повторном вызове условие уже не выполнится. Если платёж приходит параллельно, одной проверки `NOT EXISTS` недостаточно для межтабличного правила. Обе операции должны согласованно блокировать заказ и повторно проверять состояние или выполняться при подходящей изоляции с обработкой конфликта. Вернём заказ в исходное состояние.

```sql
rollback;
```

`CALL` запускает процедуру как самостоятельную команду. Процедура может отдавать выходные параметры. Управление транзакциями внутри процедуры имеет ограничения, в частности оно недоступно при вызове внутри явного блока транзакции. Функция не может завершить внешнюю транзакцию.

#### Триггер без написания процедурного кода

Триггер связывает событие с триггерной функцией. Воспользуемся встроенной `suppress_redundant_updates_trigger()`. Она пропускает обновление, если значения строки остались прежними.

```sql
create trigger skip_same_product
before update on shop.products
for each row execute function suppress_redundant_updates_trigger();
```

В дереве pgAdmin откроем **Tables → products → Triggers**. Теперь проверим попытку записать тот же остаток. В изменяющем CTE `RETURNING` возвращает строки, которые действительно были обновлены.

```sql
begin;
with unchanged as (
    update shop.products set stock = stock where id = 2 returning id
)
select count(*) as rows_written from unchanged;
```

![Встроенная триггерная функция пропустила неизменившуюся строку](../_png/pg-lab-09-trigger.png)

`rows_written` равно нулю. Замените `stock = stock` на `stock = stock + 1` и повторите только часть от `WITH` до конца запроса. Получится единица. Откатываем опыт, созданный до `BEGIN` триггер останется.

```sql
rollback;
```

- `BEFORE` срабатывает до операции, позволяет изменить или пропустить строку. `AFTER` удобен для истории изменений. Запись аудита в таблицу той же транзакции также откатится при `ROLLBACK`.
- `INSTEAD OF` позволяет определить поведение изменения строки через представление. `FOR EACH ROW` означает вызов для каждой строки, `FOR EACH STATEMENT` — для команды в целом.
- В строковом триггере `OLD` содержит предыдущее состояние при обновлении или удалении, `NEW` — новое при вставке или обновлении. DDL-события отслеживают отдельные event triggers.
- Для положительной цены проще `CHECK`. Триггер полезен, когда штатного ограничения недостаточно. Стоимость проверки каждой строки, повторные вызовы и порядок срабатывания особенно заметны на массовых изменениях.

[Процедуры](https://www.postgresql.org/docs/19/xproc.html) · [CREATE TRIGGER](https://www.postgresql.org/docs/19/sql-createtrigger.html) · [Встроенные триггерные функции](https://www.postgresql.org/docs/19/functions-trigger.html)

Дальше → [[#Практика 10. Читаем план до и после индекса|Практика 10. Читаем план до и после индекса]]

---

## Глава 10. Индексы и планы запросов

### Индексы и их цена

Индекс — отдельная структура данных, которая ускоряет подходящие условия поиска, соединения и сортировку, но не делает таблицу «быстрой вообще». PostgreSQL по умолчанию создаёт B-tree: он подходит для равенства, диапазонов, `order by` и проверки уникальности. Первичный ключ и ограничения `unique` уже создают уникальные индексы, а внешний ключ на дочерней таблице — нет; индекс на его столбцах часто нужен для соединений и для быстрых `update`/`delete` родительской строки.

Каждый индекс занимает место, вытесняет данные из кэша и удорожает `insert`, `update`, `delete`, `vacuum`, резервное копирование и репликацию. Индекс добавляют под измеренный запрос, а не под каждый столбец. На загруженной production-таблице обычно рассматривают `create index concurrently`: он меньше мешает записи, но работает дольше, выполняет больше работы и не допускается внутри блока транзакции.

```sql
create table app.orders (
    order_id bigint generated always as identity primary key,
    customer_id bigint not null references app.customers (customer_id),
    total_amount numeric(12,2) not null,
    status text not null,
    created_at timestamptz not null default now()
);

create index idx_orders_customer_id
    on app.orders (customer_id);
```

### Составные, частичные и покрывающие индексы

В составном B-tree порядок столбцов важен: равенства по левым столбцам и затем условие диапазона обычно сильнее всего сужают сканирование. Частичный индекс хранит только строки, удовлетворяющие предикату; планировщик применит его, только если сможет доказать, что условие запроса подразумевает этот предикат. Индекс выражения полезен, когда запрос использует ровно такое выражение, например `lower(email)`.

`include` добавляет неключевые значения в листья индекса и иногда позволяет index-only scan. Эти столбцы не участвуют в поиске и уникальности, зато увеличивают индекс; широкие или часто изменяемые поля следует включать осторожно. Один индекс под реальный шаблон запроса обычно лучше нескольких почти одинаковых.

```sql
create index idx_orders_customer_created_paid
    on app.orders (customer_id, created_at desc)
    include (total_amount)
    where status = 'paid';

create unique index idx_users_email_normalized
    on app.users (lower(email));
```

### GIN, GiST, BRIN и специализированные индексы

Помимо B-tree PostgreSQL предоставляет hash, GiST, SP-GiST, GIN и BRIN. Hash обслуживает равенство, но B-tree часто универсальнее. GIN — инвертированный индекс для массивов, `jsonb` и полнотекстового поиска; он хорошо читает составные значения, но может быть дорогим при записи. GiST — каркас для диапазонов, геометрии, пересечений и поиска ближайших значений, а SP-GiST полезен для естественно разбиваемых пространств вроде префиксов и точек.

BRIN хранит сводки по диапазонам физических блоков. Он очень мал и особенно полезен на огромных таблицах, где значение коррелирует с порядком строк, например время в append-only журнале, но возвращает кандидатов с последующей перепроверкой. Тип индекса выбирают по операторам запроса и доступному operator class, а результат подтверждают планом и нагрузочным измерением.

```sql
create index idx_articles_tags_gin
    on app.articles using gin (tags);

create index idx_bookings_period_gist
    on app.bookings using gist (booked_during);

create index idx_events_created_brin
    on app.events using brin (created_at)
    with (pages_per_range = 128);
```

### EXPLAIN, ANALYZE и статистика

`explain` показывает предполагаемый план, а `explain analyze` действительно выполняет запрос и дополняет план фактическими строками и временем. Сравнивайте прежде всего оценённое и фактическое число строк: большой разрыв часто указывает на устаревшую статистику, зависимые столбцы или неудачный предикат. `buffers` показывает обращения к буферам, но один запуск не заменяет измерения на репрезентативных данных с учётом прогретого и холодного кэша.

`analyze` собирает статистику, обычно этим занимается autovacuum. После большой загрузки данных ручной `analyze` может помочь раньше. Важно: `explain analyze` для `insert`, `update`, `delete` и `merge` выполняет изменения. Транзакция с `rollback` отменит обычные изменения БД, но всё равно выполнит триггеры и функции; внешние побочные эффекты могут оказаться необратимыми.

```sql
analyze app.orders;

explain (analyze, buffers, settings)
select order_id, total_amount
from app.orders
where customer_id = 42
  and status = 'paid'
order by created_at desc
limit 20;

begin;
explain (analyze, buffers, wal)
update app.orders
set status = 'archived'
where created_at < current_date - interval '1 year';
rollback;
```

### Практика 10. Читаем план до и после индекса

Для таблицы из четырёх заказов дешевле прочитать несколько строк, чем искать их по индексу. Сделаем журнал из 100 000 событий. На каждого из тысячи покупателей приходится ровно 100 событий. Задача — получить пять последних событий покупателя 42.

```sql
create table shop.events as
select n as event_id, n % 1000 as customer_id,
       timestamp '2026-01-01' + n * interval '1 minute' as created_at
from generate_series(1, 100000) as n;
analyze shop.events;
```

Выполним запрос с текстовым планом. В pgAdmin для этого достаточно обычной кнопки запуска. `TIMING OFF` отключает измерение времени каждого узла, `COSTS OFF` сокращает вывод. Для сравнения оценок с реальным числом строк уберите `COSTS OFF`.

```sql
explain (analyze, buffers, costs off, timing off)
select event_id, created_at from shop.events
where customer_id = 42
order by created_at desc
limit 5;
```

![До создания индекса видны Seq Scan, отбрасывание 99 900 строк и сортировка](../_png/pg-lab-10-before.png)

План читаем от вложенных операций к верхним. `Seq Scan` проверил всю таблицу, `Rows Removed by Filter` показывает 99 900 отброшенных строк. `Sort` выбрал пять последних из оставшихся ста, а `Limit` ограничил выдачу. Теперь создадим индекс под условие равенства и порядок чтения.

```sql
create index events_customer_time
on shop.events (customer_id, created_at desc) include (event_id);
```

Повторяем тот же запрос.

```sql
explain (analyze, buffers, costs off, timing off)
select event_id, created_at from shop.events
where customer_id = 42
order by created_at desc
limit 5;
```

![После добавления индекса план начинается с Index Only Scan и обходится без отдельной сортировки](../_png/pg-lab-10-after.png)

В нашем запуске `Index Only Scan` прочитал первые пять подходящих записей уже в нужном порядке. `event_id` можно взять из индекса благодаря `INCLUDE`. Число `Heap Fetches` зависит от карты видимости страниц. Сразу после загрузки оно может быть больше нуля. Сравниваем узлы, строки и `Buffers`, время одного запуска зависит от состояния кэша. Индекс увеличивает размер базы и стоимость записи. Измените условие так, чтобы оно охватило почти всех покупателей, и попробуйте убрать `LIMIT`.

| Узел плана | Что делает |
|---|---|
| `Index Scan` | Ищет ключи в индексе, затем обращается к строкам таблицы |
| `Bitmap Index Scan` и `Bitmap Heap Scan` | Собирают адреса совпадений и читают нужные страницы таблицы |
| `Nested Loop` | Для каждой внешней строки ищет совпадения во внутреннем источнике. Проверяем число `loops` |
| `Hash Join` | Строит хеш-таблицу по одной стороне и ищет в ней ключи другой |
| `Merge Join` | Идёт одновременно по двум упорядоченным входам |
| `HashAggregate` | Хранит состояние агрегатов по группам. При нехватке памяти возможна запись на диск |

`actual rows` у повторяемого узла показывает среднее за проход. Учитываем `loops`, иначе можно пропустить тысячи мелких обращений. Если оценки сильно расходятся с фактом, проверяем статистику, распределение данных и зависимости столбцов.

[Чтение планов](https://www.postgresql.org/docs/19/using-explain.html)

Дальше → [[#Практика 11. Размеры и ожидания|Практика 11. Размеры и ожидания]]

---

## Глава 11. Хранение и диагностика

### Что происходит при записи

Обычная таблица хранит версии строк на страницах. Основное хранилище называют heap, отдельную версию строки — tuple. Размер страницы стандартной сборки обычно 8 КиБ. TOAST позволяет сжимать большие значения и выносить их за пределы основной строки.

Проследим путь изменения остатка кружек.

1. Сервер находит нужную страницу. Если её ещё нет в буферном кэше `shared_buffers`, страницу нужно прочитать.
2. `UPDATE` создаёт новую версию строки. Старую ещё могут видеть другие транзакции. При наличии места на той же странице и отсутствии изменений столбцов, важных для обычных индексов, возможен HOT Update без новых записей в этих индексах.
3. Для обычной журналируемой таблицы изменения описываются в журнале WAL. Записи журнала должны попасть на устойчивое хранилище раньше соответствующих изменённых страниц. При стандартном локальном синхронном подтверждении `COMMIT` ждёт сохранения WAL, сами страницы данных можно записать позднее.
4. Контрольная точка ограничивает объём журнала, который придётся воспроизвести после аварии. При запуске сервер применяет необходимые записи WAL. Видимость строк определяется состоянием транзакций.
5. Когда старые версии уже никому не нужны, `VACUUM` освобождает место для повторного использования и поддерживает карту видимости. Долгое удержание старого снимка может мешать очистке. Избыточно разросшиеся таблицы и индексы называют bloat.

#### Память и временные файлы

`work_mem` относится к отдельным операциям вроде сортировки. В одном плане таких операций может быть несколько, а параллельные исполнители и другие сессии увеличивают общий расход памяти. Если в плане указаны `external merge` или временные чтения и записи, изучаем размер промежуточного набора и возможность убрать сортировку. Повышение общего лимита для всего сервера требует оценки одновременной нагрузки.

### Практика 11. Размеры и ожидания

Сравним таблицы магазина и журнал из [[#Практика 10. Читаем план до и после индекса|главы 10]]. `pg_table_size` учитывает вспомогательные структуры таблицы, включая TOAST, `pg_indexes_size` — её индексы. Счётчики живых и мёртвых версий приблизительны и обновляются с задержкой.

```sql
select relname, n_live_tup, n_dead_tup,
       pg_size_pretty(pg_table_size(relid)) as table_size,
       pg_size_pretty(pg_indexes_size(relid)) as indexes_size
from pg_stat_user_tables
where schemaname = 'shop' and relname in ('items', 'orders', 'events')
order by pg_total_relation_size(relid) desc;
```

![Размеры таблиц и индексов рядом с оценками количества строк](../_png/pg-lab-11-stats.png)

Если запрос внезапно стал медленным, сначала определяем, выполняется ли он или ждёт. Воспроизведём ожидание из главы 8.

1. В A повторяем первый блок из [[#Практика 8. Две сессии и одна строка|опыта с блокировкой]] и оставляем транзакцию открытой.
2. В B с включённым Auto commit выполняем `select id from shop.products where id = 1 for update` без `NOWAIT`. Запрос будет ждать.
3. В третьем Query Tool выполняем диагностику. Одновременно в других вкладках ничего не меняем.

```sql
select pid, state, wait_event_type, wait_event,
       pg_blocking_pids(pid) as blockers
from pg_stat_activity
where datname = current_database() and state <> 'idle'
order by pid;
```

![Активный запрос ждёт Lock, в blockers указан PID удерживающего строку процесса](../_png/pg-lab-11-activity.png)

Ищем `wait_event_type = 'Lock'` и непустой массив `blockers`. В нём PID блокирующей сессии. На снимке её удерживал тестовый запрос `pg_sleep`, поэтому у неё видно `Timeout / PgSleep`. В ручном опыте это обычно `idle in transaction`. Номера процессов при каждом подключении свои.

**Освобождаем строку.** В A выполняем `ROLLBACK`, дожидаемся завершения запроса в B и повторяем диагностику. Если автоматическое подтверждение было выключено, завершаем транзакцию также в B.

Для детализации блокировок служит `pg_locks`. Если долгий запрос уже закончился, `pg_stat_activity` не заменит историю. Расширение `pg_stat_statements` накапливает статистику нормализованных запросов. Полезно сравнить число вызовов, суммарное время и среднее время. Тысячи быстрых вызовов иногда обходятся дороже редкого медленного отчёта. Расширение требует предварительной настройки сервера.

[WAL](https://www.postgresql.org/docs/19/wal-intro.html) · [Мониторинг](https://www.postgresql.org/docs/19/monitoring-stats.html) · [Статистика запросов](https://www.postgresql.org/docs/19/pgstatstatements.html)

Дальше → [[#Практика 12. Покупатели двух организаций|Практика 12. Покупатели двух организаций]]

---

## Глава 12. Роли и права

### Роли и принцип наименьших привилегий

Роль приложения не должна быть superuser, владельцем таблиц или создателем ролей и баз. Практичная схема разделяет владельца объектов без права входа, роль миграций, runtime-роль сервиса и групповую роль только для чтения. Миграции временно делают `set role app_owner`, runtime получает лишь необходимые DML-права, а человеку или отчётному сервису назначают членство в `app_readonly`.

Пароли и сертификаты не записывают в SQL-файлы, командную строку или репозиторий. Их передаёт доверенное хранилище через механизм драйвера или защищённый файл с корректными правами.

Следующий блок — самостоятельный фрагмент целевой конфигурации. Он предполагает, что `app_db` и схема `app` уже существуют; если роли уже существуют, повторно создавать их не нужно. В учебной `pg_lab` эти команды выполнять не требуется.

```sql
create role app_owner nologin;
create role app_migrator login noinherit nosuperuser nocreatedb nocreaterole;
create role app_runtime login noinherit nosuperuser nocreatedb nocreaterole noreplication;
create role app_readonly nologin;

grant app_owner to app_migrator;
alter database app_db owner to app_owner;
alter schema app owner to app_owner;
```

### GRANT, REVOKE и права по умолчанию

Проверяйте права на каждом уровне: подключение к базе, `usage` на схему, операции над таблицами, последовательностями и функциями. Права владельца нельзя ограничить обычным `revoke`, поэтому runtime не должен владеть объектами. После отзыва стандартных прав у `public` выдавайте только необходимое; владельцу схемы отдельно остаётся право создавать объекты.

`alter default privileges` действует только на будущие объекты и только для указанной роли-создателя. Если миграции не делают `set role app_owner`, настроенные для `app_owner` значения не сработают. Существующие объекты требуют отдельного `grant` или `revoke`.

```sql
revoke all on database app_db from public;
revoke create on schema public from public;

grant connect on database app_db to app_runtime, app_readonly;
grant usage on schema app to app_runtime, app_readonly;
grant select, insert, update, delete on all tables in schema app to app_runtime;
grant select on all tables in schema app to app_readonly;
grant usage, select on all sequences in schema app to app_runtime;

alter default privileges for role app_owner in schema app
    grant select, insert, update, delete on tables to app_runtime;
alter default privileges for role app_owner in schema app
    grant select on tables to app_readonly;
alter default privileges for role app_owner in schema app
    grant usage, select on sequences to app_runtime;
alter default privileges for role app_owner
    revoke execute on functions from public;
alter default privileges for role app_owner in schema app
    grant execute on functions to app_runtime;
```

### pg_hba.conf, SCRAM и TLS

`pg_hba.conf` проверяется сверху вниз: применяется первая строка, совпавшая по типу соединения, базе, роли и адресу; при неудачной аутентификации поиск следующей строки не продолжается. Поэтому правила делают узкими и располагают от наиболее конкретных к более общим; если совпадения нет, подключение отклоняется. Не используйте `trust` для сетевого доступа и не открывайте рабочую базу всему `0.0.0.0/0`; `listen_addresses`, firewall и HBA решают разные части задачи.

Для парольной аутентификации используйте `scram-sha-256`; изменение `password_encryption` не преобразует старые пароли, их нужно безопасно заменить. Для сетевого подключения сервер включает TLS и `hostssl`, а клиент использует `sslmode=verify-full` с доверенным корневым сертификатом: проверяются и цепочка сертификатов, и имя сервера. При поддержке инфраструктурой полезно требовать SCRAM channel binding.

```conf
hostssl app_db app_runtime 10.20.0.0/24 scram-sha-256
hostssl app_db app_readonly 10.20.1.0/24 scram-sha-256
```

```bash
psql "host=db.example.internal dbname=app_db user=app_runtime sslmode=verify-full sslrootcert=/etc/ssl/certs/company_ca.pem channel_binding=require"
```

### Безопасность схем, search_path и RLS

Любая схема с правом `create`, попавшая в `search_path`, фактически считается доверенной: пользователь может создать одноимённую функцию, оператор или таблицу. У runtime отзывают создание объектов, критичные запросы квалифицируют именем схемы, а `security definer`-функции фиксируют безопасный `search_path` из доверенных схем с `pg_temp` в конце. Значения передают параметрами драйвера, а не конкатенацией SQL.

RLS ограничивает строки после обычных `grant`: без подходящей политики действует default deny. Владелец таблицы обычно обходит политики, superuser и роль с `bypassrls` обходят их всегда; при необходимости владельца проверяют через `force row level security`. Контекст арендатора должен задаваться проверенным кодом приложения локально для транзакции, а не приниматься на веру из произвольного пользовательского ввода.

```sql
alter role app_runtime in database app_db
    set search_path = pg_catalog, app;

create function app.account_balance(p_account_id bigint)
returns numeric
language sql
security definer
set search_path = pg_catalog, app, pg_temp
as $$
    select balance
    from app.accounts
    where account_id = p_account_id;
$$;

revoke all on function app.account_balance(bigint) from public;
grant execute on function app.account_balance(bigint) to app_runtime;

alter table app.orders enable row level security;

create policy orders_by_tenant on app.orders
using (tenant_id = current_setting('app.tenant_id', true)::uuid)
with check (tenant_id = current_setting('app.tenant_id', true)::uuid);
```

### Практика 12. Покупатели двух организаций

До сих пор мы читали заказы от имени владельца. Проверим, какие строки получит аналитик организации 10. `GRANT` разрешает читать таблицу, а политика RLS оставляет доступными только строки этой организации.

> [!note] Права для опыта
> В изолированном учебном кластере использована локальная административная роль. Нужны право создания роли, возможность переключиться на неё и право изменять `shop.orders`. На сервере без таких прав можно пропустить опыт. Роли общие для всего кластера. Используем свободное имя, не меняем существующие роли. Если команда завершилась ошибкой, сразу выполняем `ROLLBACK`.

```sql
begin;
create role shop_reader_demo nologin;
grant usage on schema shop to shop_reader_demo;
grant select on shop.orders to shop_reader_demo;
alter table shop.orders enable row level security;
create policy tenant_10 on shop.orders for select
    to shop_reader_demo using (tenant_id = 10);
set local role shop_reader_demo;
select current_user, id, tenant_id, status from shop.orders order by id;
```

![Проверка от имени shop_reader_demo возвращает три заказа только организации 10](../_png/pg-lab-12-rls.png)

Видим 101, 102, 103. Заказ 104 относится к организации 20. В этой же вкладке завершаем опыт, отменяя создание роли, выдачу прав и политику.

```sql
rollback;
```

Повторите `select id, tenant_id from shop.orders order by id`. Владелец снова увидит четыре заказа. Для изменения существующих строк условие `USING` ограничивает их отбор, `WITH CHECK` проверяет новую версию при добавлении или обновлении.

| Модель размещения | Что учитывать |
|---|---|
| Общие таблицы с `tenant_id` | Единая миграция, но правила доступа и связи должны учитывать организацию. Составной FK из главы 2 и RLS решают разные задачи |
| Схема на организацию | Отдельные имена и права. Обновлять приходится каждую схему, важен `search_path` |
| База на организацию | Удобнее независимо восстанавливать логический дамп одной организации. Растут расходы на соединения и обновления, общие отчёты усложняются |

[Политики доступа к строкам](https://www.postgresql.org/docs/19/ddl-rowsecurity.html)

Дальше → [[#Практика 13. Проверка старых строк и разбиение истории|Практика 13. Проверка старых строк и разбиение истории]]

---

## Глава 13. Изменение схемы и секционирование

### Практика 13. Проверка старых строк и разбиение истории

#### Добавляем ограничение в работающую таблицу

Если в таблице миллионы заказов, проверка всех строк может занять существенное время. `NOT VALID` у `CHECK` или внешнего ключа откладывает проверку старых данных. Новые записи и изменённые строки должны удовлетворять правилу сразу. `VALIDATE CONSTRAINT` отдельно проверяет существующие строки.

```sql
alter table shop.orders add constraint valid_order_id
check (id > 0) not valid;
alter table shop.orders validate constraint valid_order_id;

select conname, convalidated from pg_constraint
where conrelid = 'shop.orders'::regclass and conname = 'valid_order_id';
```

![После валидации ограничение valid_order_id имеет признак convalidated равный true](../_png/pg-lab-13-migrate.png)

В учебном блоке обе стадии идут подряд. Чтобы увидеть промежуточное состояние при первом прохождении, запускаем первый `ALTER` и выборку, затем второй `ALTER` и ту же выборку. В рабочей базе стадии разделяют на короткие транзакции. Иначе сильная блокировка первого шага может удерживаться до конца второго.

Аналогично при введении обязательного поля сначала добавляют столбец, обеспечивают заполнение при новых записях, обновляют старые данные небольшими порциями и проверяют отсутствие пропусков. Затем закрепляют `NOT NULL`. Перед DDL оценивают длительность блокировок и устанавливают подходящий `lock_timeout`. Для большой обычной таблицы индекс можно строить отдельно через `CREATE INDEX CONCURRENTLY` вне блока транзакции. После ошибки проверяют, не остался ли невалидный индекс.

#### Разбиваем журнал по месяцам

Секционированная таблица задаёт общую схему и правило маршрутизации. Данные хранят дочерние секции. Разделение по строкам удобно для журнала, где выбирают недавние события и удаляют старые месяцы целиком. Вертикальное разделение, когда редко используемые столбцы выносят в связанную таблицу, решает другую задачу.

| Метод | Пример | На что обратить внимание |
|---|---|---|
| `RANGE` | События по месяцу | Границы и наличие следующей секции |
| `LIST` | Регион или группа статусов | Для нового значения нужна подходящая секция |
| `HASH` | Распределение по хешу клиента | Равномерность зависит от данных, один активный ключ останется в одной секции |

```sql
create table shop.history (
    event_day date not null, id int not null,
    primary key (event_day, id)
) partition by range (event_day);

create table shop.history_mar partition of shop.history
    for values from ('2026-03-01') to ('2026-04-01');
create table shop.history_apr partition of shop.history
    for values from ('2026-04-01') to ('2026-05-01');

insert into shop.history values ('2026-03-31', 1), ('2026-04-01', 2);
```

Вставляем строки через родителя. У марта верхняя граница 1 апреля исключена. У апреля та же дата включена. Системный столбец `tableoid` содержит идентификатор таблицы, где фактически лежит строка. Приведение к `regclass` показывает её имя.

```sql
select tableoid::regclass as partition_name, event_day, id
from shop.history order by event_day;
```

![Последний день марта и первый день апреля попали в разные секции](../_png/pg-lab-13-parts.png)

Проверим, какие секции понадобятся для отчёта за апрель.

```sql
explain (costs off)
select * from shop.history
where event_day >= date '2026-04-01' and event_day < date '2026-05-01';
```

![План апрельского отчёта содержит только history_apr](../_png/pg-lab-13-prune.png)

Исключение заведомо неподходящих секций называется **partition pruning**. В плане нет `history_mar`. Выбор способа чтения оставшейся секции — отдельное решение планировщика. Попробуйте условие только по `id`. Оно ничего не говорит о месяце, поэтому придётся учитывать обе секции.

**Цена решения.** Первичный ключ родительской таблицы включает все столбцы ключа секционирования. В нашем случае одинаковый `id` с разными датами допустим. Если нужна глобальная уникальность номера, это надо предусмотреть при выборе схемы. При секционировании по выражению обычный первичный ключ на родителе так задать нельзя.

Для новой даты за пределами обеих секций вставка завершится ошибкой, если нет секции `DEFAULT`. Следующий месяц можно подготовить заранее. `ATTACH PARTITION` подключает подходящую таблицу, `DETACH PARTITION` оставляет старую таблицу доступной отдельно. Перед удалением архива проверяем требования к сроку хранения, зависимости и возможность восстановления.

[Секционирование](https://www.postgresql.org/docs/19/ddl-partitioning.html) · [Изменение таблиц](https://www.postgresql.org/docs/19/sql-altertable.html)

Дальше → [[#Практика 14. Состояние реплики и проверка копии|Практика 14. Состояние реплики и проверка копии]]

---

## Глава 14. Репликация и восстановление

Одна и та же система должна пережить разные аварии. Если оборвалось питание, локальная копия данных и WAL позволяют завершить аварийное восстановление. Если потерян сервер, пригодится второй узел. Если ошибочный `DELETE` уже зафиксирован и доехал до всех реплик, нужна копия или возможность вернуться к моменту до удаления.

### Физическая и логическая репликация

При **физической репликации** резервный экземпляр создают из согласованной базовой копии кластера. В режиме streaming replication основной сервер передаёт записи WAL, резервный принимает их, записывает, сбрасывает на диск и воспроизводит. `LSN` обозначает позицию в журнале. Получение записи и видимость изменения на standby могут происходить в разное время. В режиме hot standby на резервном сервере можно выполнять запросы на чтение.

При **логической репликации** публикация определяет, изменения каких таблиц и операций отдавать. Подписчик может сначала скопировать начальные данные, затем применять новые изменения. Для `UPDATE` и `DELETE` нужно идентифицировать исходную строку. Обычно для `REPLICA IDENTITY` достаточно первичного ключа. DDL не передаётся подписчику автоматически. Изменения схемы согласуют отдельно. Даже если значения столбцов с `IDENTITY` переданы, текущая позиция последовательности не следует автоматически за каждым `nextval`. Перед переключением записи её проверяют отдельно.

| Вопрос | Физическая | Логическая |
|---|---|---|
| Что переносим | Изменения всего кластера на уровне WAL | Выбранные изменения данных в рамках публикации |
| Типичный сценарий | Резервный узел, масштабирование чтения | Выборочная передача, перенос данных между версиями |
| Какова цена | Требуется совместимая физическая копия | Требуется совместимая схема, возможны конфликты применения |

### Что означает подтверждение записи

По умолчанию асинхронный primary может вернуть успех до того, как запись окажется на standby. При немедленном чтении с реплики новый заказ может ещё не появиться. При аварии до передачи последних изменений они могут быть потеряны.

В синхронном режиме при настроенных синхронных репликах `synchronous_commit = on` ожидает сохранения WAL на требуемом числе таких узлов. `remote_apply` дополнительно ожидает применения. Цена — дополнительная задержка и потенциальное ожидание при недоступности нужных узлов. Гарантия относится к подтверждающим узлам. Если важно сразу увидеть собственную покупку, простой вариант — читать её с primary.

Слот репликации помогает удерживать необходимый потребителю WAL. Если потребитель перестал читать, журналы могут занять доступное место. Контролируют отставание, размер удерживаемого WAL и ограничения слота. Отставание в байтах само по себе не показывает время в секундах.

### Практика 14. Состояние реплики и проверка копии

#### Наблюдаем подключённый standby

Запускаем запрос в `pg_lab` на первичном сервере. Это только чтение статистики. На одиночной установке ожидаем **ноль строк**. Чтобы увидеть результат как на снимке, нужен отдельно запущенный и подключённый standby. Если его нет, после запроса переходим к восстановлению копии ниже. Создание другой базы внутри того же экземпляра его не заменяет.

```sql
select application_name, state, sync_state,
       pg_wal_lsn_diff(pg_current_wal_lsn(), replay_lsn) as replay_gap_bytes
from pg_stat_replication;
```

![Первичный сервер видит физическую реплику lab_standby в режиме streaming и async](../_png/pg-lab-14-stream.png)

На стенде был запущен второй экземпляр PostgreSQL 19 из физической копии первого. `streaming` означает активную передачу, `async` — асинхронный режим. В момент снимка разность позиций равна 0 байт. При следующей записи она может снова вырасти. Проверка `select pg_is_in_recovery()` на standby вернёт `true`. Для просмотра чужой статистики могут потребоваться дополнительные права.

При плановой смене ролей (**switchover**) останавливают новые записи на прежнем узле и проверяют, что нужный журнал применён. При аварийном переключении (**failover**) приходится определить, безопасно ли повысить конкретный standby до primary. До открытия записи исключают возможность параллельной работы прежнего primary, иначе две расходящиеся истории приведут к split brain. PostgreSQL предоставляет средства повышения standby. Обнаружение отказа и координация автоматического переключения требуют отдельного решения. После переключения восстанавливают резервирование.

#### Проверяем восстановление в pgAdmin

Эта часть работает и на одном сервере. Понадобятся представления из [[#Практика 7. Отмена заказа и устаревший отчёт|главы 7]], право создать ещё одну базу и утилиты `pg_dump` и `pg_restore` подходящей версии. Если pgAdmin не находит их или сообщает о несовместимости, проверяем **Preferences → Paths → Binary paths**. Для сервера 19 используем комплект 19. Номер версии в выводе `psql` может отличаться.

1. В дереве нажимаем правой кнопкой на **pg_lab → Backup…**. Через значок папки выбираем доступное место для нового файла `pg_lab.dump`, оставляем формат **Custom**, нажимаем **Backup**. Дожидаемся успешного завершения в **Processes**.

![Диалог Backup для исходной базы pg_lab с форматом Custom](../_png/pg-lab-14-backup.png)

2. Через **Databases → Create → Database…** создаём пустую `pg_lab_restore`. Открываем **Restore…** именно у новой базы и выбираем созданный файл. Проверяем имя базы в заголовке окна. Запускаем восстановление и проверяем журнал в **Processes**. При повторении создаём ещё одну пустую цель.

![Диалог Restore у отдельной базы pg_lab_restore](../_png/pg-lab-14-restore.png)

3. Открываем новый Query Tool на `pg_lab_restore`. Проверяем имя базы вместе с контрольными значениями. Для сравнения выполняем тот же запрос и в исходной `pg_lab`.

```sql
select current_database() as db, count(*) as paid_orders,
       sum(total) as revenue
from shop.sales;
```

![В восстановленной базе pg_lab_restore три оплаченных заказа на 2050](../_png/pg-lab-14-copy.png)

При исходных данных после всех откатов ожидаем заказы 101, 102 и 104. Совпадение числа строк и суммы — первая проверка. В реальной процедуре восстановления проверяют также внешние ключи, владельцев, права, расширения и контрольные отчёты. Сравниваем время восстановления с допустимым простоем (RTO), а возраст доступных данных с допустимой потерей данных (RPO).

[Физическая репликация](https://www.postgresql.org/docs/19/warm-standby.html) · [Ограничения логической репликации](https://www.postgresql.org/docs/19/logical-replication-restrictions.html) · [Переключение](https://www.postgresql.org/docs/19/warm-standby-failover.html)

Дальше → [[#Практика 15. Как один крупный клиент перегружает узел|Практика 15. Как один крупный клиент перегружает узел]]

### Справка по резервному копированию в терминале

Ниже — отдельные примеры для условного окружения `app_db`. Пути, роли и имена новых баз подставляют для своей среды. В Query Tool команды оболочки не выполняются.

### Логические дампы pg_dump

`pg_dump` делает согласованный логический снимок одной базы без остановки сервера, но не сохраняет общие для кластера роли и tablespace. Plain-формат — читаемый SQL для `psql`. Custom (`-Fc`) и directory (`-Fd`) предназначены для `pg_restore`, позволяют выбирать объекты и менять порядок; directory поддерживает параллельный dump, а custom и directory — параллельное восстановление. Такие копии удобны для переноса между архитектурами и обычно на более новую версию PostgreSQL.

Проверяйте stderr и код завершения команды. Directory-цель не должна существовать до запуска, а параллельный dump создаёт несколько подключений и увеличивает нагрузку.

```bash
pg_dump --format=plain --file=/srv/backups/app_db.sql app_db
pg_dump --format=custom --file=/srv/backups/app_db.dump app_db
pg_dump --format=directory --jobs=4 --file=/srv/backups/app_db_dir app_db
```

### Восстановление через psql и pg_restore

Plain SQL восстанавливают через `psql`, архивы — через `pg_restore`. Восстановление проверяют в заранее созданной чистой базе и останавливают при первой ошибке. `--clean` удаляет объекты в целевой базе, поэтому его применяют только к точно выбранной disposable-среде или по проверенному runbook.

Архив сначала можно просмотреть через `pg_restore --list`, восстановить выборочно и распараллелить. `--no-owner` полезен, когда исходных ролей нет, но после него нужно явно проверить нового владельца и права.

```bash
# Вариант 1. Текстовый дамп
createdb app_restore_sql
psql -X --set ON_ERROR_STOP=on --dbname=app_restore_sql --file=/srv/backups/app_db.sql

# Вариант 2. Архив в другую пустую базу
createdb app_restore
pg_restore --list /srv/backups/app_db.dump
pg_restore --exit-on-error --no-owner --jobs=4 --dbname=app_restore /srv/backups/app_db.dump
```

### Глобальные объекты, физические копии и PITR

Роли, tablespace и другие общие объекты сохраняют отдельно через `pg_dumpall --globals-only`; такой файл может содержать чувствительные хэши паролей и требует строгой защиты. Физическая копия охватывает кластер целиком и привязана к формату данных версии PostgreSQL. Нельзя просто копировать работающий `pgdata`: используйте согласованный snapshot при остановленном сервере либо `pg_basebackup` и документированный механизм PostgreSQL.

PITR требует базовой физической копии и непрерывной цепочки архивированных WAL до нужной точки. Одного `pg_dump` для PITR недостаточно. Настраивают `wal_level = replica` или выше, надёжное архивирование с контролем ошибок, `restore_command` и ровно одну цель восстановления; конкретную процедуру обязательно репетируют для своей платформы и версии.

```bash
pg_dumpall --globals-only --file=/srv/backups/globals.sql
pg_basebackup --pgdata=/srv/backups/base --format=plain --wal-method=stream
```

```conf
restore_command = 'cp /srv/wal_archive/%f %p'
recovery_target_time = '2026-08-23 10:15:00+03'
recovery_target_action = 'promote'
```

```bash
# Выполнять только на остановленной восстановленной копии;
# PGDATA должен указывать на её data_directory.
touch "$PGDATA/recovery.signal"
```

### Проверка восстановления и политика хранения

Копия становится доказанным backup только после успешного тестового восстановления и проверки данных, ограничений, расширений, владельцев и прав. Дамп из недоверенного источника опасен: при восстановлении сервер может выполнить произвольный SQL, выбранный superuser исходной системы. Plain-файл анализируют как код, а архив сначала превращают в SQL через `pg_restore --file` и проверяют в изолированной среде с минимальными привилегиями.

Политика хранения исходит из RPO и RTO: задаёт частоту, срок жизни полных и инкрементальных копий, непрерывность WAL для всего окна PITR, шифрование, неизменяемую/offsite-копию и контролируемое удаление. Регулярная репетиция должна включать потерю основной площадки и доступность ключей расшифрования; результаты и фактическое время восстановления фиксируют.

```bash
shasum -a 256 /srv/backups/app_db.dump
pg_restore --file=/srv/backups/review.sql /srv/backups/app_db.dump

createdb app_restore_check
pg_restore --exit-on-error --no-owner --dbname=app_restore_check /srv/backups/app_db.dump
psql -X --dbname=app_restore_check --command='select count(*) from app.orders;'
```

---

## Глава 15. Шардирование

Магазинов стало много. Требуется хранить больше данных и обслуживать больше записей, чем выдерживает один сервер. Прежде чем распределять таблицы между узлами, определим, какое именно ограничение мешает работе.

| Наблюдение | Первое решение для проверки |
|---|---|
| Поиск последних заказов читает всю таблицу | План и индекс под фильтр с сортировкой |
| Удаление старых событий надолго занимает БД | Секции по сроку хранения |
| Отчёт повторяет дорогой расчёт, допустима задержка | Материализованное представление |
| Первичный сервер перегружен чтением | Отдельная реплика, если допустимо отставание |
| Узел не вмещает данные или не выдерживает запись после оптимизации | Распределение независимых частей нагрузки по нескольким узлам |

**Шард** хранит часть общего набора данных. Ключ шардирования определяет, куда попадёт строка и какие запросы можно обслужить на одном узле. У каждого шарда могут быть свои реплики. Обычное `PARTITION BY` в PostgreSQL не организует автоматически маршрутизацию между независимыми серверами.

### Практика 15. Как один крупный клиент перегружает узел

Смоделируем 100 заказов и четыре шарда в одном SQL-запросе. Первые 80 заказов принадлежат одной организации, у оставшихся 20 разные владельцы. Сравним остаток от деления номера организации на 4 и остаток от деления номера заказа на 4. Здесь мы считаем потенциальное распределение строк. Сетевых обращений и настоящих распределённых транзакций в опыте нет.

```sql
with workload as (
    select n, case when n <= 80 then 1 else n end as tenant_id
    from generate_series(1, 100) as n
), distribution as (
    select tenant_id % 4 as shard, count(*) as by_tenant
    from workload group by 1
)
select shard, by_tenant, count(w.n) as by_order
from distribution d join workload w on w.n % 4 = d.shard
group by shard, by_tenant order by shard;
```

![При распределении по организации один шард получает 85 заказов, по номеру заказа каждый получает 25](../_png/pg-lab-15-shards.png)

По организации получили **5, 85, 5, 5**. История одного магазина целиком доступна на одном узле. Однако все заказы крупнейшего клиента попали на шард 1. Добавление серверов само по себе не разделит эту организацию, если ключ останется тем же.

По номеру заказа получили **25, 25, 25, 25**. Теперь выборка всех заказов магазина может требовать обращения ко всем четырём узлам. Равномерное число строк ещё не гарантирует равную нагрузку. Заказы отличаются количеством позиций, частотой чтения и изменениями.

### Какие таблицы должны быть рядом

Заказ, его позиции и платежи часто читаются и изменяются вместе. Если распределяем по `order_id` и для всех трёх таблиц используем согласованное размещение, проверка суммы и запись платежа могут остаться локальными. Если ключ — `tenant_id`, в дочерних таблицах тоже нужен проверяемый способ определить организацию. В учебной схеме `items` и `payments` знают только номер заказа. Один из вариантов — добавить `tenant_id` и составные внешние ключи к заказу. Это осознанное дублирование, которое защищает целостность и помогает маршрутизации.

Перед выбором ключа проверяем четыре вопроса.

1. **Уникальность.** Локальный уникальный индекс обеспечивает правило внутри шарда. Если значение должно быть уникально глобально, потребуется маршрутизация одинаковых значений на один узел, координация или другая схема идентификаторов.
2. **Связи и транзакции.** Обычный внешний ключ локальной таблицы не проверяет другой независимый сервер. Межузловые соединения передают данные, а атомарная фиксация на нескольких узлах требует координации и восстановления незавершённых операций.
3. **Общие отчёты.** Для глобального списка последних заказов придётся объединять частичные результаты и согласовывать порядок. Если один узел недоступен, нужно решить, допустим ли неполный отчёт.
4. **Перераспределение.** При переходе от остатка по модулю 4 к модулю 5 меняется размещение многих строк. Для уменьшения перемещений используют промежуточные логические сегменты с таблицей маршрутизации или согласованное хеширование. Перенос требует проверки данных и переключения записи.

При распределении по диапазонам удобно читать близкие значения, но возрастающие ключи могут перегрузить последний диапазон. Хеширование распределяет разные ключи, сохраняя проблему одного очень популярного ключа. Явная таблица маршрутизации позволяет отдельно перемещать крупные организации.

В PostgreSQL расширение `postgres_fdw` открывает доступ к удалённым таблицам. За выбор распределения и перенос данных при такой схеме отвечает проектировщик. Пример решения с распределёнными таблицами и совместным размещением — Citus. Сравнение подходов см. в [[System Design#Распределённое хранение данных]].

[postgres_fdw](https://www.postgresql.org/docs/19/postgres-fdw.html) · [Выбор ключа в Citus](https://docs.citusdata.com/en/stable/sharding/data_modeling.html)

### Проверка понимания

- Почему переоценка кружки не изменила стоимость заказа 101?
- Почему заказ на 1000 после соединения дал две разные неправильные суммы?
- Почему отмена видна в `sales` раньше, чем в `sales_snapshot`?
- Как отличить ожидание блокировки от чтения лишних страниц?
- Какой механизм поможет при потере сервера, а какой при ошибочном удалении, уже попавшем на реплику?
- Какой запрос станет дороже, если распределить данные по номеру заказа вместо номера организации?
