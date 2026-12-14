---
tags:
  - go
  - postgresql
  - gorm
---



---
# Основы

## Введение

Его преимущества: 

1. Он крайне прост в чтении и понимании
   ![](../../_png/Pasted%20image%2020260411075722.png)
   
2. У него крайне широкая стандартная библиотека
   ![](../../_png/Pasted%20image%2020260411082143.png)
   
3. Он крайне производительный
   ![](../../_png/Pasted%20image%2020260411082204.png)
   
4. У него большая экосистема
   ![](../../_png/Pasted%20image%2020260411082231.png)
   
5. В итоге, после сборки, мы получаем маленький бинарник, в котором находится полный рантайм и рабочее приложение
   ![](../../_png/Pasted%20image%2020260411082247.png)
6. Строгая статическая типизация
   ![](../../_png/Pasted%20image%2020260411082306.png)
7. Прозрачная работа с ошибками. Они являются такими же переменными
   
   ![](../../_png/Pasted%20image%2020260411082322.png)
   
8. Встроенные инструменты тестирования и форматирования
   ![](../../_png/Pasted%20image%2020260411082342.png)

## Переменные и типы

### Первое приложение

Чтобы создать первое приложение, достаточно просто создать `.go` файл и в его самое начало поместить пакет `main`. 

После этого, нужно создать функцию `main`, которая является entry-поинтом приложения. 

`main.go`
```GO
package main;

import "fmt";

func main() {
	fmt.Printf("Hello!");
}
```

И далее через команду `go run` запускаем файл.

```bash
> go run main.go
Hello!
```

Если ставим Go через Homebrew, достаточно `brew install go`. Проверить, каким компилятором пользуемся, можно через `go version`.

Попробуем теперь выполнить `gofmt -w main.go`. Куда делись все `;`? Go сам подставляет их в конце определённых строк. По этой же причине, если мы перенесём открывающую `{` у `main` на следующую строку, то после `main()` получим лишнюю точку с запятой и программа не соберётся. Для комментария на одну строку есть `//`, на несколько - `/* ... */`.

### Пакеты и модули

Пакеты - это способ разделения нашего приложения на разные части, что позволяет изолировать функциональность друг от друга и упростить поддержку. 

![](../../_png/Pasted%20image%2020260411082430.png)

Виды пакетов: 

- main - обязательный пакет, который является точкой входа в приложение
- `services /` `something / ` - наши собственные модули, в которые можем сложить всю переиспользуемую логику
- `import "fmt"`, `import "strings"` - это пакеты из стандартной библиотеки go
- `github.io/anybody/something` - это пакеты из внешних репозиториев. Их пакетный менеджер Go может стянуть прямо из любого доступного git-based репозитория.

Каждый файл в приложении обязан находиться в каком-либо пакете. 

![](../../_png/Pasted%20image%2020260411082459.png)

### Модули

Пакет позволяет реализовать модульность в кодовой базе, но не является сам по себе модулем. 

Модуль - это отдельная часть приложения со своими пакетами. Наше приложение - это app модуль со своими пакетами. Внешние зависимости - это отдельные модули со своими пакетами. 

![](../../_png/Pasted%20image%2020260411084647.png)

Для сборки всей директории через `go build` в обычном модульном режиме нам понадобится `go.mod`. Отдельный файл, как мы видели выше, можно запустить и без него.

Поэтому, перед работой с приложением, его нужно проинициализировать, как модуль: 

```bash
# локально
go mod init demo/app-1

# если будет являться пакетом
go mod init github.com/ZeiZel/gomple
```

Имя модуля выбираем по назначению: 

- если приложение локальное, то имя может быть любым
- если приложение будет публиковаться, как пакет, то обязательно нужно указать имя репозитория, пользователя и самого пакета

В итоге получится такой файл: 

`go.mod`
```mod
module github.com/ZeiZel/gomple
  
go 1.26.1
```

И теперь мы сможем собрать наше приложение в один бинарник

```bash
go build
```

После чего получим all-in-one бинарник сразу со всем нужным рантаймом под выбранную ОС и архитектуру.

```bash
> ./gomple       

Hello!%
```

А что, если мы вынесли часть кода из `main.go` во второй файл того же пакета? `go run main.go` этот файл не возьмёт. Передадим директорию целиком.

```bash
go fmt ./...
go run .
go build -o hello .
./hello
```

В обоих случаях мы компилируем программу. Просто после `run` нам не нужно самим запускать бинарник. `-o` позволяет ещё и задать ему имя. Под какую ОС и архитектуру мы собираем по умолчанию, можно посмотреть через `go env GOOS GOARCH`. При обновлении Go старый код обычно продолжает собираться благодаря [гарантиям совместимости Go 1](https://go.dev/doc/go1compat).

### Переменные и значения

Напишем небольшой калькулятор ИМТ

![](../../_png/Pasted%20image%2020260411090112.png)

`var` - способ объявления переменной

`main.go`
```go
package main;

func main() {
	var userHeight = 1.8; // float64
	var userWeight = 84; // int
	var IMT = userWeight / userHeight; // error
}
```

Эта программа выведет ошибку, так как мы не можем работать сразу с разными типами данных.

### Типы

Каждая переменная автоматически при первом присвоении данных в переменную, уже будет иметь определённый тип данных и поэтому в прошлом примере на переменной IMT вылезла ошибка. 

Как можно решить эту проблему: 

```go
// 1 - сразу указать явно тип переменной
var userWeight float64 = 84;

// 2 - указать сразу правильную переменную
var userWeight = 84.0;

// 3 - привести к float64 через отдельную конструкцию
var IMT = float64(userWeight) / math.Pow(userHeight, 2);
```

Далее исправим наше приложение

`main.go`
```go
package main;

import (
	"fmt"
	"math"
);

func main() {
	var userHeight = 1.8;
	var userWeight float64 = 84;
	var IMT = userWeight / math.Pow(userHeight, 2);
	fmt.Print(IMT);
}
```

Запускаем

```bash
> go run ./main.go

25.925925925925924
```

### Варианты записи переменных

`var` мы используем в нескольких случаях: 

1. Мы объявляем переменную вне `func`
2. Мы объявляем переменную без значения инициализатора `var userWeight float64`, но тогда обязательно нужно указать тип
3. Мы хотим явно протипизировать значение `var userWeight float64 = 84;`

В остальных случаях достаточно использовать быстрое присвоение через `:=`, который всегда выводит тип из значения и может находиться только в функциях

```go
package main  
  
import (  
    "fmt"  
    "math"
)  
  
func main() {  
    userHeight := 1.8  
    userWeight := 84.0  
    var IMT = userWeight / math.Pow(userHeight, 2)  
    fmt.Print(IMT)  
}
```

Ну и так же множественное присвоение доступно для любого из подхода в записи: 

```go
// множественное присвоение для var
var (  
    userHeight         = 1.8  
    userWeight float64 = 84  
)

// множественное присвоение для :=
userHeight, userWeight := 1.8, 84
```

Попробуем ещё раз получить рост пользователя. Нам обязательно объявлять вторую переменную под рост?

```go
userHeight := 180
userHeight, userWeight := 182, 84
fmt.Println(userHeight, userWeight) // 182 84
```

В этом блоке `userWeight` появилась впервые. Этого достаточно, чтобы воспользоваться `:=`. Если продублировать вторую строчку, то получим `no new variables on left side of :=`. Теперь для обеих нужен `=`. А вот во вложенном блоке через `:=` мы можем случайно создать локальную `userHeight` и после выхода из него снова увидеть старый рост.

### Константы

Когда мы пользуемся обычными переменными, мы можем переприсваивать значение, сколько захотим раз

`main.go`
```go
userHeight := 1.8  
userHeight = 1.9

userWeight := 84.0  
var IMT = userWeight / math.Pow(userHeight, 2)  
fmt.Print(IMT)  
```

Но когда мы пользуемся константами, мы получаем значение, которое не можем далее изменить по коду. Это неизменяемое значение

```go
package main  
  
import (  
    "fmt"  
    "math"
)  

const IMTHeightPower = 2
  
func main() {  
    userHeight := 1.8  
    userWeight := 84.0  
    var IMT = userWeight / math.Pow(userHeight, IMTHeightPower)  
    fmt.Print(IMT)  
}
```

Так же особенностью константы является то, что она при выводе типа, получает `untyped <type>`. То есть при присвоении значения из `int` диапазона, оно будет подстраиваться под то место, куда мы передадим это значение. 
Например, `math.Pow` принимает в качестве аргументов `float64` значения. Когда мы передадим туда константу с автовыведенным `int`, то `int` для этого вхождения заменится на `float64`.  

### Целочисленное деление

Допустим, рост мы получили в сантиметрах. Теперь нам нужно перевести его в метры.

```go
height := 179
fmt.Println(float64(height / 100)) // 1
fmt.Println(float64(height) / 100) // 1.79
fmt.Println(height/100, height%100) // 1 79
```

Куда делись 79 см в первом варианте? На момент деления оба числа были целыми. Мы отбросили дробную часть и уже готовую единицу привели к `float64`. У отрицательных чисел дробная часть так же отбрасывается в сторону нуля. `-179 / 100` даст `-1`, а остаток `-179 % 100` будет `-79`.

У констант есть интересная особенность. `const meters = 179.0 / 100` можно посчитать ещё на этапе компиляции. А вот подставить в это выражение переменную `height` или результат вызова `math.Pow` уже не получится.

```go
const centimeters = 256
// var height uint8 = centimeters // constant 256 overflows uint8

height := uint8(255)
height++
fmt.Println(height) // 0
```

У `uint8` всего 8 бит. В переменной после `11111111` получим `00000000`. Точно так же `uint8(n)` для переменной `n := 256` оставит младшие 8 бит. Если от пользователя прилетело число, проверяем диапазон до преобразования.

У целых есть ещё одна особенность. `height++` и `height--` в Go - отдельные инструкции. Запись из JS `next := height++` не скомпилируется. А `height += 2` в нашем случае можно прочитать как `height = height + 2`. Так же работают `-=`, `*=`, `/=` и `%=`.

## Строки и функции

### Ввод

- `\n` - позволяет перенести строку
- Метод `Scan` - позволяет получить ввод от пользователя. В него нужно передавать не просто переменную, а `&` указатель на эти данные

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "math"
)  
  
func main() {  
    var userHeight float64  
    var userWeight float64  
    fmt.Print("__ Калькулятор ИМТ __ \n")  
    fmt.Print("Введите свой рост в метрах: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
    var IMT = userWeight / math.Pow(userHeight, 2)  
    fmt.Print("Ваш ИМТ: ", IMT)  
}
```

И в конце получаем приятный вывод в консоли:

```bash
> go build && ./gomple 

__ Калькулятор ИМТ __ 
Введите свой рост в метрах: 1.79
Введите свой вес: 100
Ваш ИМТ: 31.210012171904747%  
```

### Форматирование

Далее прокачаем наше приложение и доработаем его некоторым образом: 

1. Вместо использования `\n` для переноса строки, мы можем использовать `Println`, который сразу перенесёт строку
2. Метод `Printf` позволяет вывести отформатированную строку. 
	1. `%v` - это базовый шаблон в строке, который позволит вставить `v` - variable 
	2. `%.0f` округляет число для вывода до целого, а `%.1f` оставит одну цифру после точки. Само значение переменной не изменится.

```go
package main  
  
import (  
    "fmt"  
    "math"
)  
  
func main() {  
    var userHeight float64  
    var userWeight float64  
    fmt.Println("__ Калькулятор ИМТ __")  
    fmt.Print("Введите свой рост в см: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
    var IMT = userWeight / math.Pow(userHeight/100, 2)  
    fmt.Printf("Ваш ИМТ: %.0f", IMT)  
}
```

```bash
> go build && ./gomple

__ Калькулятор ИМТ __
Введите свой рост в см: 190
Введите свой вес: 100
Ваш ИМТ: 28
```

А как понять, что у нас лежит в переменной, если мы отдали вывод на откуп `%v`?

```go
fmt.Printf("%T |%8.2f|\n", IMT, IMT) // float64 |   27.70| при 190 см и 100 кг
fmt.Printf("%q %t %d %b %x\n", "см", true, 10, 10, 10) // "см" true 10 1010 a
```

`%T` выведет тип, `8` задаёт минимальную ширину всего поля, а `.2` оставляет две цифры после точки. Через `%q` удобно увидеть пробелы и переносы строк в нашем вводе. `%t` выводит bool, а последние три значения - одно и то же число в разных системах счисления. Дальше нам ещё пригодятся `%p` для адреса, `%+v` для структуры с именами полей и `%#v` для записи значения в синтаксисе Go.

### Многострочные

Многосрочные выражения записываются через использование обратной одинарной кавычки. Все табы, переносы, пробелы применяются в рамках неё as is. Модификаторы строк не применяются (`\n`). 

`main.go`
```go
	fmt.Printf(`__ Калькулятор ИМТ __  
Введите свой рост в см: %.1f `, 12.2)
```

### Создание форматированных строк

Чтобы сохранять результаты вывода и форматирования, можно пользоваться теми же самыми методами из `fmt` для вывода, но с префиксом `S`

`main.go`
```go
package main  
  
import (  
    "fmt"  
    "math")  
  
func main() {  
    var userHeight float64  
    var userWeight float64  
    fmt.Println("__ Калькулятор ИМТ __")  
    fmt.Print("Введите свой рост в см: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
    var IMT = userWeight / math.Pow(userHeight/100, 2)  
    result := fmt.Sprintf("Ваш ИМТ: %.0f", IMT)  
    fmt.Println(result)  
}
```

### Создание функции

Функция `main` является базовой в любом Go приложении и она вызывается сразу. 

Создаются новые функции аналогично `main`, только уже в них мы можем передавать аргументы. 

`main.go`
```go
package main  
  
import (  
    "fmt"  
    "math")  
  
func main() {  
    var userHeight float64  
    var userWeight float64  
    fmt.Println("__ Калькулятор ИМТ __")  
    fmt.Print("Введите свой рост в см: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
    var IMT = userWeight / math.Pow(userHeight/100, 2)  
    outputResult(IMT)  
}  

// func outputResult(imt, floatNumber float64) 
// func outputResult(imt float64, someString string) 
func outputResult(imt float64) {  
    result := fmt.Sprintf("Ваш ИМТ: %.0f", imt)  
    fmt.Println(result)  
}
```

### Возвращение значения

Чтобы вернуть значение из функции, нужно воспользоваться ключевым словом `return` и указать, какие данные должна возвращать эта функция

`main.go`
```go
package main  
  
import (  
    "fmt"  
    "math")  
  
const IMTPower = 2  
  
func main() {  
    var userHeight float64  
    var userWeight float64  
    fmt.Println("__ Калькулятор ИМТ __")  
    fmt.Print("Введите свой рост в см: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
    IMT := calculateIMT(userWeight, userHeight)  
    outputResult(IMT)  
}  
  
func outputResult(imt float64) {  
    result := fmt.Sprintf("Ваш ИМТ: %.0f", imt)  
    fmt.Println(result)  
}  
  
// возвращает float64
func calculateIMT(weight, height float64) float64 {  
    // сразу считаем и возвращаем результат
    return weight / math.Pow(height/100, IMTPower)  
}
```

```bash
> go run ./main.go 

__ Калькулятор ИМТ __
Введите свой рост в см: 128
Введите свой вес: 128
Ваш ИМТ: 78
```

#### Несколько значений возврата строки

Так же функция может вернуть сразу несколько значений. Для этого нам нужно: 

1. Объявить в результате функции несколько типов `(float64, float64)`
2. Вернуть в return значения через запятую

`main.go`
```go
package main  
  
import (  
    "fmt"  
    "math")  
  
const IMTPower = 2  
  
func main() {  
    fmt.Println("__ Калькулятор ИМТ __")  
    userWeight, userHeight := getUserInput()  
  
    IMT := calculateIMT(userWeight, userHeight)  
    outputResult(IMT)  
}  
  
func outputResult(imt float64) {  
    result := fmt.Sprintf("Ваш ИМТ: %.0f", imt)  
    fmt.Println(result)  
}  
  
func calculateIMT(weight, height float64) float64 {  
    return weight / math.Pow(height/100, IMTPower)  
}  
  
func getUserInput() (float64, float64) {  
    var userHeight float64  
    var userWeight float64  
  
    fmt.Print("Введите свой рост в см: ")  
    fmt.Scan(&userHeight)  
    fmt.Print("Введите свой вес: ")  
    fmt.Scan(&userWeight)  
  
    return userWeight, userHeight  
}
```

### Scope функций

- Скоупом функции является всё, что находится в `{}`.
- Вызывать функции можно только в рамках других функций. 

Так же в Go есть альтернативная запись возврата значения, когда мы при объявлении возвращаемого типа определяем переменную и сразу в коде меняем её значение. В конце останется просто оставить `return` без его явного использования. 

```go
func calculateIMT(weight, height float64) (IMT float64) {  
    IMT = weight / math.Pow(height/100, IMTPower)  
    return  
}
```

## Управление потоком

### Типы данных

![](../../_png/Pasted%20image%2020260411200105.png)

![](../../_png/Pasted%20image%2020260411202043.png)

![](../../_png/Pasted%20image%2020260411202204.png)

Если объявить `var height int` и ничего не присвоить, то какое значение мы передадим в калькулятор? В Go у каждого типа есть своё нулевое значение. Для чисел это `0`, для `bool` - `false`, для `string` - `""`. У указателя, слайса, map, канала, функции и интерфейса - `nil`. В структуре и массиве это правило применится к каждому полю и элементу.

У `int8`, `int16`, `int32`, `int64` и их беззнаковых вариантов `uint8` ... `uint64` размер указан прямо в имени. `int` и `uint` занимают 32 или 64 бита в зависимости от платформы. Для дробных чисел есть `float32` и `float64`, для комплексных - `complex64` и `complex128`. `byte` и `rune` - это другие имена для `uint8` и `int32`.

### If

Конструкция `if` позволяет реализовать нам базовое ветвление, при котором мы передаём условие и в теле условия выполняем операцию, если условие `true`

`main.go`
```Go
func main() {
	fmt.Println("__ Калькулятор ИМТ __")
	userWeight, userHeight := getUserInput()

	IMT := calculateIMT(userWeight, userHeight)

	// условие
	isLean := IMT < 16

	// если ИМТ меньше 16, то сделаем вывод в консоль
	if isLean {
		fmt.Println("У вас слишком малый вес")
	}

	outputResult(IMT)
}
```

И далее выводим оценку

```bash
> go run ./main.go

__ Калькулятор ИМТ __
Введите свой рост в см: 195
Введите свой вес: 54
У вас слишком малый вес
Ваш ИМТ: 14
```

### Булева логика

Логическое И - оба условия верны, то только тогда true

![](../../_png/Pasted%20image%2020260413164934.png)

Логическое ИЛИ - если хотя бы одно true, то вернём true

![](../../_png/Pasted%20image%2020260413165000.png)

Логическое отрицание - инвертируем ответ

![](../../_png/Pasted%20image%2020260413165021.png)

Допустим, в наш калькулятор передали рост в сантиметрах. Выведем количество полных метров, если есть хотя бы один.

```go
if height := 179; height > 0 && height/100 > 0 {
	fmt.Println(height / 100)
}
```

Переменная `height` будет видна в условии и во всех ветках этого `if`. За его пределами её уже не будет. Просто написать `if height`, как в JS, мы не можем. В условии обязательно должен получиться `bool`.

Порядок тоже важен. В `count != 0 && sum/count > 10` при нулевом `count` до деления мы не дойдём. В `count == 0 || sum/count <= 10` правую часть пропустим, если слева уже получили `true`. Это короткое замыкание.

### else if

Конструкция `else if` позволяет проверить дополнительное условие в том случае, если предыдущее не выполнилось, так как там условие было false. `else if` не выполнится, если предыдущее условие выполнилось. 

`main.go`
```go
func main() {
	fmt.Println("__ Калькулятор ИМТ __")
	userWeight, userHeight := getUserInput()

	IMT := calculateIMT(userWeight, userHeight)

	if IMT < 16 {
		fmt.Println("У вас слишком малый вес")
	} else if IMT <= 18.5 {
		fmt.Println("У вас средний недостаточный вес")
	} else {
		fmt.Println("У вас избыточный вес")
	}

	outputResult(IMT)
}
```

### Switch

Конструкция `switch-case` позволяет проверить равность значения или правдивость условия и выполнить операцию внутри блока

`main.go`
```go
func main() {
	fmt.Println("__ Калькулятор ИМТ __")
	userWeight, userHeight := getUserInput()

	IMT := calculateIMT(userWeight, userHeight)

	// проверяем, если IMT = определённому значению, то выполняем операцию
	switch IMT {
	case 1:
		fmt.Println("Ваш индекс массы тела равен 1")
	case 2:
		fmt.Println("Ваш индекс массы тела равен 2")
	}

	// если в switch не указать значение, то в case можно проверять условия и выполнять код в блоке
	switch {
	case IMT < 16:
		fmt.Println("У вас слишком малый вес")
	case IMT >= 16:
		fmt.Println("Ваш ИМТ чуть лучше плохого")
	}

	if IMT < 16 {
		fmt.Println("У вас слишком малый вес")
	} else if IMT <= 18.5 {
		fmt.Println("У вас средний недостаточный вес")
	} else {
		fmt.Println("У вас избыточный вес")
	}

	outputResult(IMT)
}
```

Допустим, на вопрос о повторном расчёте пользователь может ответить и на английском, и на русском. Под каждый ответ делать отдельный `case` не придётся.

```go
switch answer {
case "д", "да", "y", "yes":
	fmt.Println("Повторяем расчёт")
default:
	fmt.Println("Выходим")
}
```

После совпадения мы выйдем из `switch` и без `break`. Если в конец первого блока дописать `fallthrough`, то после «Повторяем расчёт» сразу выведется «Выходим». Мы безусловно провалимся в тело следующей ветки, даже если у неё было своё условие.

### Циклы

В отличие от других ЯПов, в GO существует только один вид цикла - for. С помощью него можно сделать любые переборы 

![](../../_png/Pasted%20image%2020260413170601.png)

Классическая запись цикла `for`. Прямо сейчас она выведет 10 чисел: от 0 до 9. 

```go
for i := 0; i < 10; i++ {
	fmt.Printf("%d\n", i)
}
```

```bash
> go run ./main.go

0
1
2
3
4
5
6
7
8
9
```

Тут `for` будет выполняться пока условие не станет `false`. Грубо говоря, это аналог `while` из других языков.  

```go
var i int = 0; 

for i < 10 {
	fmt.Printf("%d\n", i)
	i++
}
```

А такая запись образует бесконечный цикл, так как тут нет никаких условий. 

```go
for {
	fmt.Printf("%d\n", i)
}
```

Начиная с Go 1.22 первый цикл можно сократить до `for i := range 10 { fmt.Println(i) }`. Получим те же индексы с 0 по 9. Если нам просто нужно выполнить действие 10 раз, то и индекс можно выкинуть - `for range 10 { ... }`.

### break и continue

Так же, если нам нужно модифицировать прохождение циклов и управлять ими, то мы можем воспользоваться: 

- `continue` - оператор, который пропустит выполнение цикла в данной итерации
- `break` - остановит выполнение цикла

`main.go`
```go
for i := 0; i < 10; i++ {
	if i%2 == 0 {
		continue
	}

	fmt.Printf("%d\n", i)

	if i == 7 {
		fmt.Println("loop breaked")
		break
	}
}
```

```bash
❯ go run ./main.go
1
3
5
7
loop breaked
```

#### Повторение ввода



`main.go`
```go
package main

import (
	"fmt"
	"math"
)

const IMTPower = 2

func main() {
	fmt.Println("__ Калькулятор ИМТ __")

	for {
		userWeight, userHeight := getUserInput()
		IMT := calculateIMT(userWeight, userHeight)
		outputResult(IMT)

		isUserChoiceContinue := selectUserChoice()

		if !isUserChoiceContinue {
			break
		}
	}
}

func selectUserChoice() bool {
	fmt.Println("Хотите ли вы продолжить ввод? y/n")

	isContinue := ""

	for {
		fmt.Scan(&isContinue)

		if isContinue == "y" || isContinue == "Y" {
			fmt.Println("Повтор")
			return true
		} else if isContinue == "n" {
			fmt.Println("До свидания")
			return false
		} else {
			fmt.Println("Введено неверное значение")
			continue
		}
	}
}

func outputResult(imt float64) {
	switch {
	case imt < 16:
		fmt.Println()
	case imt >= 16:
		fmt.Println("Ваш ИМТ чуть лучше плохого")
	}
}

func calculateIMT(weight, height float64) (IMT float64) {
	IMT = weight / math.Pow(height/100, IMTPower)
	return IMT
}

func getUserInput() (float64, float64) {
	var userHeight float64
	var userWeight float64

	fmt.Print("Введите свой рост в см: ")
	fmt.Scan(&userHeight)
	fmt.Print("Введите свой вес: ")
	fmt.Scan(&userWeight)

	return userWeight, userHeight
}
```

```bash
> go run ./main.go

__ Калькулятор ИМТ __
Введите свой рост в см: 190
Введите свой вес: 100
Ваш ИМТ чуть лучше плохого
Хотите ли вы продолжить ввод? y/n
sdf
Введено неверное значение
dsf
Введено неверное значение
sdf
Введено неверное значение
e
Введено неверное значение
Y
Повтор
Введите свой рост в см: 190
Введите свой вес: 100
Ваш ИМТ чуть лучше плохого
Хотите ли вы продолжить ввод? y/n
y
Повтор
Введите свой рост в см: 190
Введите свой вес: 90
Ваш ИМТ чуть лучше плохого
Хотите ли вы продолжить ввод? y/n
n
До свидания
```

### Error

Ошибка в Go - это такое же значение, как и любое другое, которое возвращает функция. Его обязательно нужно обрабатывать. 

Для работы с ошибками в Go используется библиотека `errors`. С помощью неё можно создать инстанс ошибки через функцию `New`, которая принимает в себя ошибку формата UPPER_CASE. 

- `nil` - это значение, которое говорит об "отсутствии значения"
- Обычно, ошибки возвращают последним значением из функции. 

`main.go`
```Go
func main() {
	fmt.Println("__ Калькулятор ИМТ __")

	for {
		userWeight, userHeight := getUserInput()
		
		// получаем ошибку вторым аргументом
		IMT, err := calculateIMT(userWeight, userHeight)
		// обрабатываем ошибку
		if err != nil {
			fmt.Println(err)
			continue
		}

		outputResult(IMT)

		isUserChoiceContinue := selectUserChice()

		if !isUserChoiceContinue {
			break
		}
	}
}

func calculateIMT(weight, height float64) (float64, error) {
	// если пользователь ввёл не числа, а любые другие символы или значения меньше нуля
	if weight <= 0 || height <= 0 {
		// то вернём нулевой ИМТ и ошибку
		return 0, errors.New("VALUES_MUST_BE_EXISTED")
	}
	
	IMT := weight / math.Pow(height/100, IMTPower)
	
	// а если всё хорошо, то вернём nil
	return IMT, nil
}
```



```bash
> go run ./main.go

__ Калькулятор ИМТ __
Введите свой рост в см: d
Введите свой вес: d
VALUES_MUST_BE_EXISTED
Введите свой рост в см: asdasd
Введите свой вес: VALUES_MUST_BE_EXISTED
Введите свой рост в см: Введите свой вес: VALUES_MUST_BE_EXISTED
Введите свой рост в см: Введите свой вес: VALUES_MUST_BE_EXISTED
Введите свой рост в см: 190
Введите свой вес: 100
Ваш ИМТ чуть лучше плохого
Хотите ли вы продолжить ввод? y/n
```

Если нам нужно проигнорировать ошибку (или любую другую возвращаемую переменную), то мы можем просто указать её с `_` нижнего подчёркивания и она будет игнорироваться. 

```go
IMT, _ := calculateIMT(userWeight, userHeight)
```

### Panic

`panic` прерывает обычное выполнение в текущей горутине. Если панику не перехватить, то приложение завершится с ненулевым кодом выхода.

Таким экстренным выводом нам стоит пользоваться, когда приложение не может продолжать работу. 

Для примера посмотрим, что произойдёт при ошибке ввода. В самой утилите мы сможем обработать её и попросить ввести данные ещё раз.

`main.go`
```go
func main() {
	fmt.Println("__ Калькулятор ИМТ __")

	for {
		userWeight, userHeight := getUserInput()
		IMT, err := calculateIMT(userWeight, userHeight)
		if err != nil {
			// fmt.Println(err)
			// continue

			panic("Произошла ошибка ввода данных")
		}

		outputResult(IMT)

		isUserChoiceContinue := selectUserChice()

		if !isUserChoiceContinue {
			break
		}
	}
}

```

В выводе мы получим ошибку с указанием `пакет.функция` места ошибки

```bash
> go run ./main.go

__ Калькулятор ИМТ __
Введите свой рост в см: asd
Введите свой вес: panic: Произошла ошибка ввода данных

goroutine 1 [running]:
main.main()
        /Users/zeizel/projects/go/main.go:21 +0x84
exit status 2
```



В данном случае мы сами уронили приложение на вводе, который вполне могли обработать через `continue`. Оставим `panic` для ситуаций, когда мы ошиблись в самом коде. Например, `regexp.MustCompile` с некорректной регуляркой, которую мы сами прописали в приложении, вызовет панику. Если регулярку вводит пользователь, возьмём `regexp.Compile` и проверим `err`. К тому, что происходит со стеком при панике, ещё вернёмся после [[#Defer]].

## Array и Slice

### Массивы

Массив - это объединение однотипных данных, которые кладутся в свою ячейку памяти и им присваивается свой определённый индекс. 

![](../../_png/Pasted%20image%2020260413191540.png)

Объявление массива происходит через присвоение конструкции `[<длина>]<тип>{<значения...>}`

```go
package main

func main() {
	var transactions [3]int
	transactions = [3]int{1, 2, 3}
	banks := [4]string{"Tinkoff", "Alfa", "Sber", "Sovcombank"}
}
```

### Работа с массивами

`Println` умеет выводить массивы. Если мы выделим больше памяти под массив, но не зададим все значения, то у нас значения будут проставлены их дефолты (для int - 0, для string - "")

`main.go`
```Go
package main

import "fmt"

func main() {
	transactions := [3]int{1, 2}
	banks := [4]string{"Tinkoff", "Alfa"}

	fmt.Println(transactions) // [1 2 0]
	fmt.Println(banks)        // [Tinkoff Alfa  ]

	// обращаемся к значению
	fmt.Println(transactions[0]) // 1

	// меняем значение
	banks[0] = "Точка"

	fmt.Println(banks) // [Точка Alfa  ]
}
```

Допустим, в каждом банке мы провели по три транзакции. Теперь индексом банка можно получить сразу все его транзакции.

```go
banks := [...][3]int{
	{100, -20, 10},
	{200, -50},
}
before := banks
banks[1][2] = 15
fmt.Println(before[1], banks[1]) // [200 -50 0] [200 -50 15]
fmt.Println(before == banks)     // false
```

`...` тут попросит компилятор посчитать количество банков. Получим ровно `[2][3]int`. Присваиванием мы скопировали весь массив. Сравнить два таких массива можно, так как их типы совпадают и сами элементы можно сравнить.

Если обратиться к `banks[2]`, то ошибку увидим при сборке. А если индекс получим от пользователя и он введёт 2, то уже в рантайме получим `panic: runtime error: index out of range [2] with length 2`.

### slice

Механизм slice позволяет нам взять из массива только определённый диапазон значений: 

- 1 - это начальный индекс, который мы берём
- 3 - это конечный индекс, до которого не включительно мы берём значение

![](../../_png/Pasted%20image%2020260413200042.png)

```go
func main() {
	// базовый массив
	transactions := [5]int{1, 2, 3, 4, 5}

	fmt.Println(transactions) // [1 2 3 4 5]

	// слайсы от базы
	slice := transactions[1:3]
	fromToEnd := transactions[1:]
	startTo := transactions[:4]
	all := transactions[:]

	fmt.Println(slice)     // [2 3]
	fmt.Println(fromToEnd) // [2 3 4 5]
	fmt.Println(startTo)   // [1 2 3 4]
	fmt.Println(all)       // [1 2 3 4 5]
}
```

### Cap и Len

Слайсы имеют другую природу работы с массивами в Go. 

Когда мы просто присваиваем другой переменной наш массив, мы копируем массив из одной ячейки памяти в другую. Таким образом мы удваиваем занятое место в памяти, что может быть не всегда эффективно. 

Когда мы применяем `slice`, то место мы уже используем более эффективно, так как мы создаём определённое окошко на данные, с которыми будет работать разработчик. 

Но представим такую ситуацию, что мы создадим ещё один слайс поверх нашего слайса, как в примере. `transactionsNewPartial` будет слайсом над слайсом `transactionsPartial`, в которой будет только один элемент. Сам по себе `transactionsNewPartial` работает сейчас с отдельной ячейкой от оригинального массива. Однако, если мы решим вывести вместимость (`cap`) и длину (`len`), то увидим разные значения - длина `transactionsNewPartial` будет равна 1, а вместимость `4`

`main.go`
```go
package main

import "fmt"

func main() {
	// базовый массив
	transactions := [5]int{1, 2, 3, 4, 5}

	// переприсваиваем этот массив
	transactionsNew := transactions
	transactionsNew[0] = 30 // и меняем значение

	fmt.Println(transactions)    // оригинальный массив [1 2 3 4 5]
	fmt.Println(transactionsNew) // его копия           [30 2 3 4 5]

	transactionsPartial := transactions[1:] // берём слайс
	transactionsPartial[0] = 120 // присваиваем другое значение

	fmt.Println(transactions)        // [1 120 3 4 5]
	fmt.Println(transactionsPartial) // [120 3 4 5]

	transactionsNewPartial := transactionsPartial[:1]
	transactionsNewPartial[0] = 150

	fmt.Println(transactions)           // [1 150 3 4 5]
	fmt.Println(transactionsNewPartial) // [ 150 ]
	fmt.Println(
		"transactionsPartial", 
		len(transactionsPartial), 
		cap(transactionsPartial)
	) // transactionsPartial 1 4
	fmt.Println(
		"transactionsNewPartial", 
		len(transactionsNewPartial), 
		cap(transactionsNewPartial)
	) // transactionsNewPartial 1 4

	// переприсвоим слайсу самого себя, но увиличим окно под capacity 
	transactionsNewPartial = transactionsNewPartial[0:4]

	fmt.Println(
		"transactionsNewPartial: restored", 
		len(transactionsNewPartial), 
		cap(transactionsNewPartial)
	) // transactionsNewPartial: restored 4 4
}
```

По сути: 

- `len` - это длина текущего инстанса, который у нас на руках (длина окошка, длина самого массива)
- `cap` - это потенциальная вместимость данного элемента

`cap` показывает реальную вместимость данного элемента, включая слайсы. Но показывает он только вместимость, которая идёт слева направо (от стартовой точки слайса и до самого конца массива, не включая выбранный участок). 

В примере с `transactionsNewPartial`, мы смогли увеличить его окно за счёт capacity его родителя-ссылки, который хранил эту вместимость. Так как мы сделали слайс в `transactionsNewPartial` с 0 до 1 элемента, то у нашего родителя `transactionsPartial` осталась его прошлая вместимость справа (после 1 индекса) ещё в 3 элемента, что оставило нам пул, который мы смогли вернуть `transactionsNewPartial`. 

![](../../_png/Pasted%20image%2020260413201752.png)

### Динамические массивы

Динамические массивы в Go реализованы за счёт слайсов. При начальной инициализации массива, мы обязаны опустить длину массива (не указывать её). Таким образом мы создадим сразу слайс. Затем, с помощью функции `append`, мы сможем добавить новый элемент в массив. 

Сам `append` смотрит на capacity массива и, если его не хватает, то сначала увеличивает вместимость, а потом уже добавляет элемент.

```Go
package main  
  
import "fmt"  
  
func main() {  
    transactions := []int{1, 2, 3, 4, 5}  
    newTransactions := append(transactions, 4)  
  
    fmt.Println(transactions)    // [1 2 3 4 5]
    fmt.Println(newTransactions) // [1 2 3 4 5 4]
}
```

Если мы хотим просто расширить наш массив со слайсом, то мы можем просто переприсвоить к старому массиву новый из `append`

```Go
package main  
  
import "fmt"  
  
func main() {  
    transactions := []int{1, 2, 3, 4, 5}  
    transactions = append(transactions, 4)  
  
    fmt.Println(transactions)  
}
```

Однако нужно отметить, что `append` создаёт новый указатель на новый массив в памяти, поэтому если мы через него увеличим старый массив, то ссылка оборвётся

То есть в этом примере мы создаём `temp` переменную из слайса `transactions`, где второй мы расширили через `append` и вместо того, чтобы в `temp` у нас появился новый элемент, мы получаем два разных массива. Теперь в обеих переменных указатели на разные массивы

```Go
package main  
  
import "fmt"  
  
func main() {  
    transactions := []int{1, 2, 3, 4, 5}  
    temp := transactions  
    transactions = append(transactions, 4)  
  
    fmt.Println(temp)         // [1 2 3 4 5]
    fmt.Println(transactions) // [1 2 3 4 5 4]
}
```

Так же `append` позволяет добавить сразу несколько значений

```Go
package main  
  
import "fmt"  
  
func main() {  
    transactions := []int{1, 2, 3, 4, 5}  
    transactions = append(transactions, 4, 5, 6, 7)
}
```

#### Unpack

А если нам нужно смёрджить другой слайс в наш, то тут поможет `unpack` синтаксис, который деструктуризирует массив и применит его как список аргументов через запятую

```Go

func main() {  
    transactions := []int{1, 2, 3, 4, 5}  
    transactions2 := []int{6, 7, 8}  
    transactions = append(transactions, transactions2...)
}
```

#### массив транзакций

Пример задания массива транзакций

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
    var transactions []float64  
  
    for {  
       transaction := scanTransaction()  
  
       if transaction == 0 {  
          break  
       }  
  
       transactions = append(transactions, transaction)  
    }  
  
    fmt.Println(transactions)  
}  
  
func scanTransaction() float64 {  
    var transaction float64  
    fmt.Print("Введите транзакцию: ")  
    fmt.Scan(&transaction)  
    return transaction  
}
```

### циклы по массивам

Циклы по массивам реализуются через оператор `range`, который возвращает первым аргументом `index`, а вторым само значение `value`

`main.go`
```Go
func main() {
	tr1 := []int{1,2,3,4,5}
	
	for index, value := range tr1 {
		fmt.Println(index, value)
	}
}
```

```bash
> go run ./main.go 

0 1
1 2
2 3
3 4
4 5
```

#### Рассчёт баланса

Реализуем полностью логику рассчёта баланса в зависимости от транзакций, которые введёт пользователь

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
    var transactions []float64  
    var sum float64  
  
    for {  
       transaction := scanTransaction()  
  
       if transaction == 0 {  
          break  
       }  
  
       transactions = append(transactions, transaction)  
    }  
  
    for _, transaction := range transactions {  
       sum += transaction  
    }  
  
    fmt.Println(sum)  
}  
  
func scanTransaction() float64 {  
    var transaction float64  
    fmt.Print("Введите транзакцию: ")  
    fmt.Scan(&transaction)  
    return transaction  
}
```

```bash
> go run ./main.go 

Введите транзакцию: 12
Введите транзакцию: 20
Введите транзакцию: -30
Введите транзакцию: 40
Введите транзакцию: 100
Введите транзакцию: n
142
```

### Make

Операция `append` в Go каждый раз проводит операцию увеличения пространства. Она сильно медленнее, чем просто добавление нового элемента в массив. Поэтому есть метод создания массива сразу с определённым capacity, что ускоряет запись

Операция `make` позволит создать слайс с массивом, у которого уже заранее будет предопределено capacity фиксированного размера. 

Первым аргументом мы передаём тип массива, который нам нужно будет создать. Вторым аргументом определяется количество начальных значений + capacity. Дефолтно устанавливаются начальные значения под выбранный тип. Сам `make` возвращает слайс. 

```Go
tr1 := make([]string, 2) // получим ["", ""]
tr1 = append(tr1, "1") // получим ["", "", "1"], так как значения уже были 
```

Третим аргументом задаётся максимальный capacity, с которым создаётся slice

```Go
tr1 := make([]string, 0, 2) // получим [2]int{}
tr1 = append(tr1, "1") // ["1"] 
```

Однако, если мы выйдёт за пределы capacity, то наш массив станет сразу из capacity 2 в 4 из-за особенностей **увеличения cap**

```Go
package main  
  
import "fmt"  
  
func main() {  
    tr := make([]string, 0, 2)  
    fmt.Println(len(tr), cap(tr)) // 0 2 # cap 2
    tr = append(tr, "1")  
    fmt.Println(len(tr), cap(tr)) // 1 2
    tr = append(tr, "2")  
    fmt.Println(len(tr), cap(tr)) // 2 2
    tr = append(tr, "3")  
    fmt.Println(len(tr), cap(tr)) // 3 4 - момент X, когда cap стал 4
    fmt.Println(tr)               // [1 2 3]
}
```

### Увеличение cap

Увеличение cap в Go происходит с помощью функции по определённой схеме, которая в простом виде представлена в исходниках Go. 

В [этом файле](https://github.com/golang/go/blob/master/src/runtime/slice.go) расписана логика работы слайсов в Go. 

У нас всего есть 3 проверки: 

1. Если новое значение cap больше предыдущего в 2 раза, то ставим просто новое значение
2. Если старое значение cap меньше трешхолда (который = 256), то cap увеличится в два раза 
3. Уже далее, когда cap 256 и более, то мы плавно будем снижать до 1.25 множитель добавленных cap при увеличении slice на каждой итерации

`src / runtime / slice.go`
```Go
// nextslicecap computes the next appropriate slice length.
func nextslicecap(newLen, oldCap int) int {
	newcap := oldCap
	doublecap := newcap + newcap
	if newLen > doublecap {
		return newLen
	}

	const threshold = 256
	if oldCap < threshold {
		return doublecap
	}
	for {
		// Transition from growing 2x for small slices
		// to growing 1.25x for large slices. This formula
		// gives a smooth-ish transition between the two.
		newcap += (newcap + 3*threshold) >> 2

		// We need to check `newcap >= newLen` and whether `newcap` overflowed.
		// newLen is guaranteed to be larger than zero, hence
		// when newcap overflows then `uint(newcap) > uint(newLen)`.
		// This allows to check for both with the same comparison.
		if uint(newcap) >= uint(newLen) {
			break
		}
	}

	// Set newcap to the requested cap when
	// the newcap calculation overflowed.
	if newcap <= 0 {
		return newLen
	}
	
	return newcap
}
```

### Куда пропала транзакция

Хотим отдельно посчитать баланс за первые два дня и добавить к ним комиссию. Остальные транзакции нам ещё понадобятся.

```go
transactions := []int{100, -20, 50}
days := transactions[:2]
days = append(days, -5)
fmt.Println(days)         // [100 -20 -5]
fmt.Println(transactions) // [100 -20 -5]
```

А где наши 50? Длина `days` была равна 2, а `cap` остался 3. Мы как раз поместились в исходный массив и затёрли третью операцию.

Запустим пример заново, поменяв одну строку.

```go
days := transactions[0:2:2] // low:high:max
```

Длина у нас `high - low`, а `cap` теперь `max - low`. Добавить комиссию в старый массив уже некуда. `append` вернёт слайс на новый массив, в исходном останется 50.

А что, если мы до `append` сделаем `days[0] = 0`? В исходном массиве так же будет 0. Мы ограничили возможность дописывать в хвост, а первые два элемента у нас всё ещё общие. Для независимого расчёта скопируем их.

```go
days := make([]int, 2)
n := copy(days, transactions)
fmt.Println(n, days) // 2 [100 -20]

// либо сразу через пакет slices
days = slices.Clone(transactions[:2])
```

`copy` берёт меньшую из двух длин. Если написать `make([]int, 0, 2)`, то мы скопируем ровно 0 элементов. Если из копии нужно убрать вторую транзакцию, напишем `days = slices.Delete(days, 1, 2)`. Правая граница так же не включается. `Delete` сдвинет элементы в том же массиве, поэтому порядок действий важен. Сначала копируем, потом удаляем.

А вот в `var days []int` вполне можно сразу делать `days = append(days, 100)`. У `nil` слайса нулевые `len` и `cap`, при обходе `range` не будет ни одной итерации.

## Map

### Map

Map - это базовая конструкция списка ключ-значение.  

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
	// map[<тип_ключа>]<тип_значения>
    m := map[string]string{  
       "google": "https://google.com",  
    }  
  
    fmt.Println(m)  
}
```

```bash
> go run ./main.go 

map[google:https://google.com]
```

### Изменение Map

Изменение и добавление значений в Map выглядит подобным образом, как и для массивов. Только в качестве ключей, мы используем предопределённые по типу значения

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
    m := map[string]string{  
       "yahoo": "yahoo.com",  
    }  
    fmt.Println(m)  
    fmt.Println(m["yahoo"])  
    m["yahoo"] = "https://yahoo.com"  
    fmt.Println(m)  
    m["Google"] = "https://google.com"  
    m["Yandex"] = "https://yandex.ru"  
    fmt.Println(m)  
    delete(m, "Yandex")  
    delete(m, "Y")  
    fmt.Println(m["Y"])  
    fmt.Println(m)  
}
```

```bash
> go run ./main.go 

map[yahoo:yahoo.com]
yahoo.com
map[yahoo:https://yahoo.com]
map[Google:https://google.com Yandex:https://yandex.ru yahoo:https://yahoo.com]
			# пустая строка, так как получаем не существующее значение
map[Google:https://google.com yahoo:https://yahoo.com]
```

А если мы уже создали закладку, но ещё не заполнили URL, то как отличить её от удалённой?

```go
bookmarks := map[string]string{"Go": ""}
url, ok := bookmarks["Go"]
fmt.Printf("%q %t\n", url, ok) // "" true
delete(bookmarks, "Go")
url, ok = bookmarks["Go"]
fmt.Printf("%q %t\n", url, ok) // "" false
```

В обоих случаях получили пустую строку. Нас интересует второй результат - есть ли сам ключ в map. Если хотим очистить сразу все закладки, вызовем `clear(bookmarks)`. Сама map останется, и в неё можно будет записать новые ссылки.

Если вместо литерала написать `var bookmarks map[string]string`, то мы сможем точно так же читать, удалять и обходить ключи. Но при первой записи получим `panic: assignment to entry in nil map`. Для записи нужна инициализация через `{}` или `make`.

Какой тип можно положить в ключ? Нам нужно уметь сравнить два ключа через ` == `. Подойдёт даже `[2]string` из имени папки и закладки. А вот `[]string`, map и функции сравниваются только с `nil`. С `map[any]string` мы перенесём эту проблему в рантайм. Попытка положить в ключ слайс закончится паникой.

### Итерация по Map

Итерация по Map работает так же, как и с массивами

`main.go`
```go
func main() {
	m := map[string]int{ "a": 1, "b": 2 }
	
	for key, value := range m {
		fmt.Println(key, value)
	}
}
```

```bash
> go run ./main.go 

b 2
a 1
```

При следующем запуске мы вполне можем получить сначала `a`, потом `b`. Порядок обхода map не гарантирован. Если хотим каждый раз выводить закладки в одном порядке, соберём ключи в слайс, отсортируем через `slices.Sort` и уже по нему возьмём значения из map.

#### Утилита закладок

Далее реализуем утилиту для сохранения закладок. Map станет основным инструментом для хранения данных в формате ключ-значение. 

`main.go`
```Go
package main  
  
import "fmt" 
  
func main() {  
    bookmarks := map[string]string{}  
  
    fmt.Println("Приложение для закладок")  
  
    for {  
       variant := getMenu()  
  
       switch variant {  
       case 1:  
          printBookmarks(bookmarks)  
       case 2:  
          bookmarks = addBookmark(bookmarks)  
       case 3:  
          bookmarks = deleteBookmark(bookmarks)  
       case 4:  
          break  
       }  
    }  
}  
  
func getMenu() (variant int) {  
    fmt.Println("Выберите вариант: ")  
    fmt.Println("1. Посмотреть закладки")  
    fmt.Println("2. Добавить закладку")  
    fmt.Println("3. Удалить закладку")  
    fmt.Println("4. Выход")  
    fmt.Scan(&variant)  
    return variant  
}  
  
func printBookmarks(bookmarks map[string]string) {  
    if len(bookmarks) == 0 {  
       fmt.Println("Закладок пока нет")  
    }  
  
    for key, value := range bookmarks {  
       fmt.Println(key, ": ", value)  
    }  
}  
  
func addBookmark(bookmarks map[string]string) map[string]string {  
    var newBookmarkKey string  
    var newBookmarkValue string  
  
    fmt.Println("Добавление закладки")  
  
    fmt.Print("Введите ключ: ")  
    fmt.Scan(&newBookmarkKey)  
    fmt.Print("Введите значение: ")  
    fmt.Scan(&newBookmarkValue)  
  
    bookmarks[newBookmarkKey] = newBookmarkValue  
  
    return bookmarks  
}  
  
func deleteBookmark(bookmarks map[string]string) map[string]string {  
    var deleteBookmarkKey string  
  
    fmt.Println("Удаление закладки")  
  
    fmt.Print("Введите ключ: ")  
    fmt.Scan(&deleteBookmarkKey)  
  
    delete(bookmarks, deleteBookmarkKey)  
  
    return bookmarks  
}
```

```bash
> go run ./main.go 

Приложение для закладок

Выберите вариант:
1. Посмотреть закладки
2. Добавить закладку
3. Удалить закладку
4. Выход
1

Закладок пока нет

Выберите вариант:
5. Посмотреть закладки
6. Добавить закладку
7. Удалить закладку
8. Выход
2

Добавление закладки
Введите ключ: yandex
Введите значение: https://ya.ru

Выберите вариант:
9. Посмотреть закладки
10. Добавить закладку
11. Удалить закладку
12. Выход
1

yandex :  https://ya.ru

Выберите вариант:
13. Посмотреть закладки
14. Добавить закладку
15. Удалить закладку
16. Выход
3

Удаление закладки
Введите ключ: yandex

Выберите вариант:
17. Посмотреть закладки
18. Добавить закладку
19. Удалить закладку
20. Выход
1

Закладок пока нет

Выберите вариант:
21. Посмотреть закладки
22. Добавить закладку
23. Удалить закладку
24. Выход
4
```

### Labels

Когда мы запускаем `break` внутри `switch`, который находится в другой итерационной конструкции (`for` или такой же `switch`), то мы применяем остановку для дальнейшего выполнения именно этой конструкции. 

И теперь, указав Label Menu, мы сможем на него сослаться, чтобы указать, что мы прерываем не выполнение `switch`, а выполнение `for`

```Go
func main() {  
    bookmarks := map[string]string{}  
  
    fmt.Println("Приложение для закладок")  
  
Menu:  
    for {  
       variant := getMenu()  
  
    Switch:  
       switch variant {  
       case 1:  
          printBookmarks(bookmarks)  
       case 2:  
          bookmarks = addBookmark(bookmarks)  
       case 3:  
          bookmarks = deleteBookmark(bookmarks)  
       case 4:  
          break Menu  
       }  
    }  
}
```

### Type alias

Для оптимизации записи длинных типов, мы можем воспользоваться ключевым словом `type`, которое позволит в себя положить определение типа элемента. 

Это даёт эффективное переиспользование типа и более понятное обозначение бизнес-сущности, которая привязана к определённому элементу

`main.go`
```Go
type bookmarkMap = map[string]string  
  
func main() {  
    bookmarks := bookmarkMap{}  
  
    fmt.Println("Приложение для закладок")
    
// ...

func addBookmark(bookmarks bookmarkMap) bookmarkMap {
```

### Свой тип и псевдоним

До этого `type bookmarkMap = map[string]string` помог нам сократить запись. А сможет ли он защитить от ошибки? Допустим, мы перепутали местами имя закладки и ссылку.

```go
type Name = string
type URL = string

func save(name Name, url URL) {
	fmt.Println(name, url)
}
```

```go
name := Name("Go")
url := URL("https://go.dev")
save(url, name) // https://go.dev Go
```

Почему это скомпилировалось? Мы просто дали типу `string` ещё два имени. Уберём `=` в обоих объявлениях.

```go
type Name string
type URL string
```

```text
cannot use url (variable of string type URL) as Name value in argument to save
```

Теперь у нас два разных типа. Вызываем `save(name, url)`. Для передачи в функцию, которая ожидает именно `string`, понадобится `string(url)`. Дальше мы сможем повесить на свой `URL` методы так же, как на структуру. Для этого сам тип должен быть определён в нашем пакете.

### Побитовые операции и iota

Далее дадим возможность поделиться папкой с закладками. Один пользователь может только посмотреть ссылки, второй - ещё и добавить свою, а мы можем всё это плюс удалить закладку.

Можно передать три `bool`. А что, если нам нужно сохранять все эти настройки в одном числе? Допустим, просмотр - 1, добавление - 2, удаление - 3. Дадим человеку возможность смотреть и добавлять. Получим `1 + 2 = 3`. Как теперь понять, может ли он удалять?

Попробуем выделить на каждое действие ровно один разряд.

```text
удалить   добавить   посмотреть
   0          0           1       = 1
   0          1           0       = 2
   1          0           0       = 4
```

`main.go`
```go
package main

import "fmt"

type Permission uint8

const (
	view Permission = 1 << iota
	add
	remove
)

func main() {
	rights := view | add
	fmt.Printf("%03b\n", rights) // 011
	fmt.Println(rights&add != 0) // true
	fmt.Println(rights&remove != 0) // false
}
```

Откуда взялись 1, 2 и 4? В первом объявлении блока `const` значение `iota` равно 0. На каждом следующем объявлении оно увеличивается на единицу. Если мы не написали выражение, то Go повторит предыдущее уже с новым `iota`. В следующем блоке `const` отсчёт пойдёт заново.

- `1 << 0` - оставляем `001`
- `1 << 1` - сдвигаем единицу на одну позицию влево, получаем `010`
- `1 << 2` - сдвигаем на две позиции, получаем `100`

`|` проставит единицу, если она есть хотя бы в одном из двух чисел на этой позиции. `&` оставит её, только если она есть в обоих. Теперь видно, как мы проверили добавление.

```text
  011   права пользователя
& 010   что проверяем
-----
  010   бит выставлен
```

А если хотим проверить сразу два права?

```go
required := add | remove
fmt.Println(rights&required != 0)       // true
fmt.Println(rights&required == required) // false
```

В первом случае нам достаточно хотя бы одного совпадения. Во втором - у пользователя должны быть **все** запрошенные права. Это как раз тот случай, когда из-за одной проверки можно разрешить удаление тому, кто умеет только добавлять.

Далее изменим права этого же пользователя.

```go
rights |= add      // 011 - повторно выдали добавление
rights |= remove   // 111 - разрешили удалять
rights &^= add     // 101 - забрали добавление
rights ^= remove   // 001 - переключили удаление
rights ^= remove   // 101 - переключили обратно
fmt.Printf("%08b\n", ^rights) // 11111010
```

Теперь понятно, почему мы не складывали права. При повторном `|= add` ничего не поменялось, а `3 + 2` уже дало бы `5`. `&^` сбрасывает указанные биты, `^` между операндами оставляет только различающиеся биты (XOR), а `^` перед одним числом инвертирует все биты его типа. Поэтому в последнем выводе мы увидели ещё и пять единиц слева.

Допустим, младшие три бита мы заняли под права, а в оставшиеся пять хотим положить номер папки от 0 до 31. Как теперь достать оба значения?

```go
folder := uint8(13) // 01101
packed := folder<<3 | uint8(rights)
fmt.Printf("%08b\n", packed)             // 01101101
fmt.Println(packed >> 3)                // 13
fmt.Println(Permission(packed & 0b111)) // 5
```

Сдвигом `<<` мы освободили справа три позиции. Обратным сдвигом `>>` выбросили права, а маской `0b111` выкинули всё, кроме прав. Если передать 32, то единица уедет за пределы байта. Проверяем диапазон до упаковки. Для отрицательного знакового числа при сдвиге вправо слева будут добавляться единицы, поэтому для таких операций удобно брать `uint8`. Сокращённая запись с присваиванием - `<<=` и `>>=`.

#### Приоритет операций

```go
fmt.Println(1 + 1 << 2)   // 5
fmt.Println((1 + 1) << 2) // 8
```

В JS первое выражение дало бы 8. В Go сдвиг находится на одном уровне с умножением. Порядок от большего приоритета к меньшему такой.

```text
унарные операции, например !x, -x, ^x
*  /  %  <<  >>  &  &^
+  -  |  ^
==  !=  <  <=  >  >=
&&
||
```

На одном уровне бинарные операции группируются слева направо. Так что при проверке прав я бы явно написал `rights & (view | add)`. Без скобок у нас бы сначала проверился просмотр, а потом мы бы сами добавили право на запись в результат.

### Make для Map

У Map есть точно такая же проблема выделения памяти для новых элементов, как и в массивах.

У Map нет capacity. Мы можем только в моменте рассчитать длину. И, в связи с этим, `make` не будет устанавливать `capacity` - он просто выделит память под определённое количество элементов сразу. 

```Go
m := make(bookmarkMap, 3)  
m["a"] = "a"  
m["b"] = "b"  
m["c"] = "c"  
fmt.Println(m)
```



## Указатели

### Все типы данных

Типы данных в Go делятся на 4 группы: 

- Base types
- Aggregate type
- Reference type
- Interface type

![](../../_png/Pasted%20image%2020260418142800.png)

#### Что именно копируем

В Go мы всегда передаём аргументы по значению. Дальше под передачей «по ссылке» будем понимать ситуацию, когда у нас копируется сам указатель или, например, описание слайса. Данные, на которые мы смотрим через эту копию, могут остаться общими.

#### Передача по ссылке

Когда мы работаем со слайсом, в функцию попадёт копия его описания с указателем на тот же массив.

![](../../_png/Pasted%20image%2020260418143232.png)

Таким образом, при передаче slice в функцию, мы будем внутри неё работать с ссылкой на значения в памяти и менять напрямую их. Такой подход позволит не переприсваивать значение из функции обратно в нашу переменную, а сразу напрямую мутировать данные

```Go
func add(a []int) {  
    a[0] = 3  
}  
  
func main() {  
    a := []int{1}  
    a[0] = 2  
    add(a)  
    fmt.Println(a) // [ 3 ]
}
```

Но если внутри `add` мы напишем `a = append(a, 4)`, длина слайса снаружи не изменится. Мы переприсвоили локальную копию. Поэтому новый слайс обычно возвращаем и делаем `a = add(a)`. С map ситуация похожая. Изменение `bookmarks["Go"]` мы увидим у вызывающего кода, а присваивание `bookmarks = make(bookmarkMap)` внутри функции ему новую map не подставит.

#### Передача по значению

Когда мы передаём в функцию значение, мы не меняем оригинальное значение, а работаем с новым экземпляром значения из аргумента

![](../../_png/Pasted%20image%2020260418144507.png)

А уже в этих двух случаях мы будем работать с разными элементами в памяти, так как в функцию будет передаваться значение, а не указатель на место этого значения в памяти. 

```Go
func add(a [1]int) {  
    a[0] = 3  
}  
  
func main() {  
    a := [1]int{}  
    a[0] = 2  
    add(a)  
    fmt.Println(a) // [ 2 ]
}
```

```Go
func add(a string) {  
    a = "2" 
}  
  
func main() {  
    a := "1"
    add(a)  
    fmt.Println(a) // "1"
}
```

#### Доработка bookmarks

В итоге мы можем переписать приложение закладок и убрать присваивание нового Map, так как это ссылочный тип данных и при передаче в функцию, мы будем внутри работать со ссылкой и менять значения во фрейме в памяти

`main.go`
```Go
package main  
  
import "fmt"  
  
type bookmarkMap = map[string]string  
  
func main() {  
    bookmarks := bookmarkMap{}  
  
    fmt.Println("Приложение для закладок")  
  
Menu:  
    for {  
       variant := getMenu()  
  
       switch variant {  
       case 1:  
          printBookmarks(bookmarks)  
       case 2:  
          addBookmark(bookmarks)  
       case 3:  
          deleteBookmark(bookmarks)  
       case 4:  
          break Menu  
       }  
    }  
}  
  
func getMenu() (variant int) {  
    fmt.Println("Выберите вариант: ")  
    fmt.Println("1. Посмотреть закладки")  
    fmt.Println("2. Добавить закладку")  
    fmt.Println("3. Удалить закладку")  
    fmt.Println("4. Выход")  
    fmt.Scan(&variant)  
    return variant  
}  
  
func printBookmarks(bookmarks bookmarkMap) {  
    if len(bookmarks) == 0 {  
       fmt.Println("Закладок пока нет")  
    }  
  
    for key, value := range bookmarks {  
       fmt.Println(key, ": ", value)  
    }  
}  
  
func addBookmark(bookmarks bookmarkMap) {  
    var newBookmarkKey string  
    var newBookmarkValue string  
  
    fmt.Println("Добавление закладки")  
  
    fmt.Print("Введите ключ: ")  
    fmt.Scan(&newBookmarkKey)  
    fmt.Print("Введите значение: ")  
    fmt.Scan(&newBookmarkValue)  
  
    bookmarks[newBookmarkKey] = newBookmarkValue  
}  
  
func deleteBookmark(bookmarks bookmarkMap) {  
    var deleteBookmarkKey string  
  
    fmt.Println("Удаление закладки")  
  
    fmt.Print("Введите ключ: ")  
    fmt.Scan(&deleteBookmarkKey)  
  
    delete(bookmarks, deleteBookmarkKey)  
}
```

### Что такое указатель

Указатель - это переменная, которая хранит адрес в памяти. 

![](../../_png/Pasted%20image%2020260418150427.png)

Чтобы получить адрес в памяти определённой переменной, нам нужно обратиться к ней с `&`

![](../../_png/Pasted%20image%2020260418150529.png)

Зачем это нужно: 

1. Мы избегаем лишнее копирование. Когда мы передаём значение напрямую в функцию, мы всегда её копируем. 
2. Мутирует значение. Указатель позволяет передать адрес в памяти и сразу изменять нужное значение

### Создание Указателя

Создаётся указатель через обращение к переменной оператором `&`. В переменную с указателем кладётся ссылка на область памяти, в котором на данный момент находится значение переменной 

```go
package main  
  
import "fmt"  
  
func main() {  
    a := 5  
    pointerA := &a
    res := double(a)  
    fmt.Println(res) // 10  
    fmt.Println(pointerA) // 0x3f1979206020
}  
  
func double(num int) int {  
    return num * 2  
}
```

### Использование Указателя

И для обращения к данным, на которые смотрит указатель, нам нужно добавить использовать dereference оператор `*`. Его мы вешаем на сами значения, с которыми работаем и на типы, у которых в начале так же должен идти star символ, что обозначает указатель `*int` 

```go
package main  
  
import "fmt"  
  
func main() {  
    a := 5  
    double(&a)  
    fmt.Println(a) // 10  
}  
  
func double(num *int) {  
    *num = *num * 2  
}
```

А что, если мы хотим отличать отсутствие лимита закладок от лимита в 0 закладок?

```go
var limit *int
fmt.Println(limit == nil) // true
limit = new(int)
fmt.Println(*limit) // 0
(*limit)++
fmt.Println(*limit) // 1
```

До вызова `new` у нас не было адреса значения, попытка сделать `*limit` привела бы к панике. `new(int)` вернул указатель на нулевой `int`. Увеличили мы именно число. Арифметики указателей, как в C++, тут нет.

Можно так же создать внутри функции `n := 10` и вернуть `&n`. Адрес локальной переменной останется валидным. Где выделить под неё память, решит компилятор. Дальше разберём это в [[#Pointer на heap]].

#### Reverse массива



```Go
package main  
  
import "fmt"  
  
func main() {  
    arr := [4]int{1, 2, 3, 4}  
    reverse(&arr)  
    fmt.Println(arr)  // [4 3 2 1]
}  
  
func reverse(arr *[4]int) {  
    for index, value := range *arr {  
       (*arr)[len(arr) - 1 - index] = value  
    }  
}
```



## Struct

### Зачем нужны

Когда мы работаем с большими объектами, нам приходится передавать их друг за другом в правильной последовательности. Часто это приводит к ошибкам по невнимательности. 

```Go
package main  
  
import "fmt"  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    outputPassword(login, password, url)  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt)  
    var res string  
    fmt.Scan(&res)  
    return res  
}  
  
func outputPassword(login, password, url string) {  
    fmt.Println(login, password, url)  
}
```

### Описание struct

Описание структуры начинается с `type <имя> struct { <поле> <тип> }`

```Go
type account struct {  
    login    string  
    password string  
    url      string  
}
```

### Создание инстанса

Отличия явной и неявной передачи аргументов в структуру: 

- Неявная
	- Нужно передавать аргументы в той же последовательности, в которой и были объявлены в структуре
	- Нужно передавать все аргументы
- Явная
	- Последовательность аргументов не важна
	- Пустой аргумент будет дефолтно равен пустому значению по типу

`main.go`
```Go  
// Просто пустой account  
accountNull := account{}  
  
// неявная передача  
account1 := account{  
    login, // login  
    "",    // password  
    url,   // url  
}  
  
// явная передача  
account2 := account{  
    url:      url,  
    password: password,  
}
```

### Передача структур

Удобство структур в том, что мы можем просто указать тип аргумента функции в виде этой структуры `acc account` и работать с этими данными, как с объектом. 

При передаче структуры напрямую в функцию, мы создаём новую копию, а не работаем со ссылкой. 

`main.go`
```Go
package main  
  
import "fmt"  
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount := account{  
       url:      url,  
       login:    login,  
       password: password,  
    }  
  
    outputPassword(userAccount)  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt + ": ")  
    var res string  
    fmt.Scan(&res)  
    return res  
}  
  
func outputPassword(acc account) {  
    fmt.Println(acc)  
    fmt.Println(acc.password)  
}
```

```bash
> go run ./main.go 

Введите логин: argver
Введите пароль: aoaoapasswrdlss
Введите URL: https://coco.co
{argver aoaoapasswrdlss https://coco.co}
aoaoapasswrdlss
```

### Использование указателей

Создаётся указатель на структуру таким же образом, как и для любого другого значения. 

Однако тут стоит отметить, что у нас есть возможность обращаться к данным структуры даже без dereference оператора. Мы можем опустить `*` и сразу обращаться к ключам структуры

Изменение структуры при передаче указателем будет работать так же, как и для других типов данных

```Go
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount := account{  
       url:      url,  
       login:    login,  
       password: password,  
    }  
  
    outputPassword(&userAccount)  
}
  
func outputPassword(acc *account) {  
    fmt.Println(acc.login, (*acc).password)  
}
```

### Rune

Rune (`rune`) - это псевдоним `int32`. При обходе строки в нём получаем кодовую точку Unicode.

Обе этих программы приведут к одному выводу: 

```Go
// проходимся по строке, как по массиву
str := "Привет!)"  
for _, ch := range str {  
    fmt.Println(ch, string(ch))  
}
```

```Go
// создаём массив рун из строки и проходимся по представлению этого массива в виде string()
str := []rune("Привет!)")  
for _, ch := range string(str) {  
    fmt.Println(ch, string(ch))  
}
```

```bash
> go run ./main.go 

1055 П
1088 р
1080 и
1074 в
1077 е
1090 т
33 !
41 )
```

#### Сколько символов в пароле

Давайте на время добавим в наш алфавит русские буквы. Сгенерировали пароль из трёх символов. Как теперь проверить длину?

```go
password := "GoЯ"
fmt.Println(len(password))                    // 4
fmt.Println(password[2])                      // 208
fmt.Println(utf8.RuneCountInString(password)) // 3
for i, ch := range password {
	fmt.Printf("%d %c\n", i, ch)
}
```

```text
0 G
1 o
2 Я
```

`string` - неизменяемая последовательность байтов. В UTF-8 на `Я` пришлось два байта. По индексу 2 взяли только первый из них. `range` же декодирует руну и отдаёт её начальную позицию **в байтах**. Если дописать `!`, у него будет индекс 4. Так же считают позиции `strings.Index` и `strings.LastIndex`.

```go
// password[2] = 'A' // cannot assign to password[2]
letters := []rune(password)
letters[2] = 'Ю'
fmt.Println(string(letters)) // GoЮ
```

Если меняем отдельные байты, можно воспользоваться `[]byte`. Но `string([]byte{0xff})` - тоже вполне допустимая строка в Go. Проверить её можно через `utf8.ValidString` из `unicode/utf8`. На некорректном байте `utf8.DecodeRuneInString` вернёт `utf8.RuneError` и размер 1. Так же поступит `range`.

Даже количество рун не всегда даст длину, которую видит пользователь. `"е\u0308"` выглядит как «ё», хотя мы передали букву и отдельно две точки над ней. Для подсчёта таких символов нужна разбивка на графемы. А в генераторе мы сами выбираем по одной руне из нашего алфавита, поэтому тут достаточно `[]rune`.

#### Генерация пароля



```Go
package main  
  
import (  
    "fmt"  
    "math/rand/v2"
)  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func main() {  
    fmt.Println(generatePassword(12))
}

func generatePassword(n int) string {  
    res := make([]rune, n)  
  
    for i := range res {  
		// rand.IntN - подставляет псевдослучайное число от 0 до переданного аргумента
		res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    return string(res)  
}
```

### Методы

Методы структуры описываются через обращение к структуре после `func` в `(<имя_структуры>)`. Таким образом мы привязываем функцию к структуре и переводим её в метод. Методы мы стараемся класть рядом со структурами. Таким образом, мы позволяем сразу обращаться функциям из инстансов структуры. 

Есть две записи создания метода под структуру, но каждая из них создаёт копию. 

```go
type account struct {  
    login    string  
    password string  
    url      string  
}

// Есть две записи: 

// 1. либо так, но придётся передавать структуру аргументом
func (account) outputPassword(acc *account) {

// 2. либо так и тут мы сразу будем подхватывать данные текущего инстанса, который вызвал метод
func (acc account) outputPassword() {  
    fmt.Println(acc.login, acc.password)  
}
```

Далее применяем в коде через вызов от инстанса структуры

```go
func main() {  
    fmt.Println(generatePassword(12))  
  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount := account{  
       url:      url,  
       login:    login,  
       password: password,  
    }  
  
    userAccount.outputPassword()  
}
```

#### Мутация struct

Для того, чтобы получить структуру указателем, достаточно в типе показать, что мы получаем указатель на структуру

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "math/rand/v2")  
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
func (acc account) outputPassword() {  
    fmt.Println(acc)  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  

func (acc *account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}  
  
func main() {  
    login := promptData("Введите логин")  
    url := promptData("Введите URL")  
  
    userAccount := account{  
       url:   url,  
       login: login,  
    }  
  
    userAccount.generatePassword(12)  
    userAccount.outputPassword()  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt + ": ")  
    var res string  
    fmt.Scan(&res)  
    return res  
}
```

```bash
> go run ./main.go 

Введите логин: asdasfffffwq
Введите URL: ya.ru
{asdasfffffwq Z*FDgggyJXwN ya.ru}
```

### Функция конструктор

Функция-конструктор - это инициализатор нашей структуры. Это условная конструкция, которую принято реализовывать в Go для начального создания объектов по структурам. Тут принято сохранять логику валидации и начальных конфигураций для создания объектов. 

```Go
func newAccount(login, password, url string) *account {  
    return &account{login, password, url}  
}  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount := newAccount(login, password, url)  
  
    userAccount.generatePassword(12)  
    userAccount.outputPassword()  
}
```

### Валидация данных + перенос генерации

Валидация данных в конструкторе - это одна из важнейших его задач. 

Пример валидации значения `url` через `url.ParseRequestURI` в рамках конструктора. 

`main.go`
```Go
package main  
  
import (  
    "errors"  
    "fmt"    "math/rand/v2"    "net/url")  
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
func (acc account) outputPassword() {  
    fmt.Println(acc)  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func (acc *account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}  
  
func newAccount(login, password, urlString string) (*account, error) {  
	// проверяем наличие логина
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
	// валидируем переданный URL
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := account{login: login, password: password, url: urlString}  
  
	// проверяем ряем наличие пароля и генерируем, если отсутствует
    if newAcc.password == "" {  
       newAcc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := newAccount(login, password, url)  
  
    if err != nil {  
		// выводим ошибку
	    fmt.Println(err)  
  
       return  
    }  
  
    userAccount.outputPassword()  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt + ": ")  
    var res string  
	// добавляем возможность ввода пустой строки
    fmt.Scanln(&res)  
    return res  
}
```

```bash
> go run ./main.go 

Введите логин: a1a
Введите пароль: 
Введите URL: ya.ru
failed parse URL

> go run ./main.go 

Введите логин: a1a
Введите пароль: 
Введите URL: https://ya.ru
{a1a NYZNjfVc2uU* https://ya.ru}
```

### Композиция

Композиция структур в Go осуществляется за счёт вложения структуры в другую структуру

`main.go`
```Go
// базовая структура
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
// новая структура на базе account
type accountWithTS struct {  
    createdAt time.Time  
    updatedAt time.Time
    // имплементируем композицию структур на базе вложения  
    account
}

// оставляем этот метод на account
func (acc *account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}

// теперь мы работаем только с новой структурой
func newAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  

	// содаём новый инстанс
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       // имплементируем account
       account: account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
    if newAcc.password == "" {  
       // обращаться к методам account мы можем напрямую, либо оригинальную структуру через account.
       newAcc.generatePassword(12)  
       newAcc.account.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := newAccountWithTS(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    userAccount.outputPassword()  
}
```

Либо мы можем воспользоваться второй записью и явно указать имя для композиции. 

Тут мы указали `acc`, поэтому теперь обращаться к методам этой структуры мы можем только напрямую

`main.go`
```Go
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
type accountWithTS struct {  
    createdAt time.Time  
    updatedAt time.Time  
    acc       account
}  
  
func (acc account) outputPassword() {  
    fmt.Println(acc)  
}  

func newAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       acc: account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
    if newAcc.acc.password == "" {  
	   // обращение ТОЛЬКО через acc.
       newAcc.acc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := newAccountWithTS(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    userAccount.acc.outputPassword()  
}
```



#### Копирование структуры

Если `acc` имеет тип `accountWithTS` из первого варианта, то `acc.login` - сокращение для `acc.account.login`. У именованного поля из второго примера придётся указать весь путь. Если встроим два типа с полем `login` на одном уровне, то получим `ambiguous selector` и тоже придётся уточнить, чей именно логин берём.

А что, если добавим каждому аккаунту список тегов и захотим отредактировать копию?

```go
acc := struct {
	Login string
	Tags  []string
}{Login: "zeizel", Tags: []string{"work"}}

draft := acc
draft.Login = "test"
draft.Tags[0] = "home"
fmt.Println(acc.Login, acc.Tags) // zeizel [home]
```

Для эксперимента даже не потребовалось объявлять отдельный тип. Создали анонимную структуру, заполнили её по именам полей и скопировали. У логина своё значение, а у двух слайсов общий массив. Поэтому до редактирования делаем `draft.Tags = slices.Clone(acc.Tags)`. С map и указателями внутри структуры так же нужно решить, какие данные оставляем общими.

Написать `draft == acc` теперь нельзя. Достаточно одного несравнимого поля, чтобы вся структура стала несравнимой. В нашем случае можно проверить `draft.Login == acc.Login && slices.Equal(draft.Tags, acc.Tags)`.

## Пакеты

### Разделение кода

Разделение кода на свои смысловые блоки - важна часть разработки. Хранение всех сущностей и логики в одном конкретном месте - это антипаттерн, так как возможность найти ответственные компоненты и быстро переключаться между разными сущностями - уже будет отсутствовать. 

Чтобы просто разделить код на разные файлы, достаточно вынести код в разные файлы в рамках одного пакета. В нашем случае - `package main`. 

Первый файл с полной логикой аккаунта: 

`account.go`
```Go
package main  
  
import (  
    "errors"  
    "fmt"    
    "math/rand/v2"    
    "net/url"    
    "time"
)  
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
type accountWithTS struct {  
    createdAt time.Time  
    updatedAt time.Time  
    acc       account}  
  
func (acc account) outputPassword() {  
    fmt.Println(acc)  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func (acc *account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}  
  
func newAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       acc: account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
    if newAcc.acc.password == "" {  
       newAcc.acc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}
```

Второй файл с основной функцией: 

`main.go`
```go
package main  
  
import "fmt"  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := newAccountWithTS(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    userAccount.acc.outputPassword()  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt + ": ")  
    var res string  
    fmt.Scanln(&res)  
    return res  
}
```

Теперь команды для запуска и сборки целого приложения должны будут включать не один корневой файл `./main.go`, а всё приложение `.`, чтобы компилятор подтянул все файлы `.go`

```bash
> go run .

> go build
```

### Добавление пакета

Деление на пакеты позволяет вынести переиспользуемую часть кода и расшарить его на несколько других пакетов, либо, в дальнейшем, вообще вынести этот пакет в отдельный модуль в рамках другого репозитория. 

![](../../_png/Pasted%20image%2020260419181715.png)

Как делить на пакеты: 

- по использованию (`utils`, `shared`) - отдельные переиспользуемые модули в разных пакетах
- по доменным / предметным областям (`user`, `payment`, `account`) - модули по сущностям 
- по бизнес-задачам (модули для сборка данных и отправки данных) - деление на модули по разному типу выполняемых задач 

Для создания нового пакета `account`, нам потребуется переименовать пакет и переместить все файлы, которые связаны с другими пакетами, кроме `main`, в одноимённую директорию

`account / account.go`
```Go
package account  
  
import (  
    "errors"  
    "fmt"    
    "math/rand/v2"    
    "net/url"    
    "time"
)
  
type account struct {  
    login    string  
    password string  
    url      string  
}  
  
type accountWithTS struct {  
    createdAt time.Time  
    updatedAt time.Time  
    acc       account}  
  
func (acc account) outputPassword() {  
    fmt.Println(acc)  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func (acc *account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}  
  
func newAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       acc: account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
    if newAcc.acc.password == "" {  
       newAcc.acc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}
```

### Импорт и экспорт

#### Экспорт

Для экспорта элементов из пакета, их нужно объявлять в PascalCase (с заглавной буквы). Больше ничего для экспорта не требуется. 

>[!warning] Не стоит открывать в мир все методы и константы. Важно соблюдать инкапсуляцию и предоставлять понятный API для взаимодействия с пакетом

`account / account.go`
```Go
package account  
  
import (  
    "errors"  
    "fmt"    "math/rand/v2"    "net/url"    "time")  
  
type Account struct {  
    login    string  
    password string  
    url      string  
}  
  
type accountWithTS struct {  
    createdAt time.Time  
    updatedAt time.Time  
    Account}  
  
func (acc Account) OutputPassword() {  
    fmt.Println(acc)  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func (acc *Account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    (*acc).password = string(res)  
}  
  
func NewAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       Account: Account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
    if newAcc.password == "" {  
       newAcc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}
```

#### Импорт

Чтобы импортировать пакет, нужно взять имя модуля

`go.mod`
```go
module github.com/ZeiZel/gomple
```

И вставить его в `import`, и в конце добавить имя вставляемого пакета. Дальше остаётся только применять экспортируемые элементы пакета с заглавной буквы

`main.go`
```Go
package main  
  
import (  
    "fmt"  

	// и далее обращаемся по имени модуля  
    "github.com/ZeiZel/gomple/account"
)  
  
func main() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := account.NewAccountWithTS(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    userAccount.OutputPassword()  
}  
  
func promptData(prompt string) string {  
    fmt.Print(prompt + ": ")  
    var res string  
    fmt.Scanln(&res)  
    return res  
}
```

### Добавление сторонних пакетов

Все пакеты для работы с Go находятся на [pkg.go.dev](https://pkg.go.dev/)

Чтобы установить в проект новую внешнюю зависимость, нам достаточно указать ссылку на github с нужным репозиторием

```bash
go get github.com/fatih/color
```

И далее мы увидим плоское представление всех зависимостей в проекте через данный файл: 

`go.mod`
```go
module github.com/ZeiZel/gomple  
  
go 1.26  
  
require (  
    github.com/fatih/color v1.19.0 // indirect  
    github.com/mattn/go-colorable v0.1.14 // indirect  
    github.com/mattn/go-isatty v0.0.20 // indirect  
    golang.org/x/sys v0.42.0 // indirect  
)
```

> - Рядом с этим файлом будет находиться `go.sum`, который будет хранить хэши всех этих пакетов, чтобы избежать подмены
> - Оба этих файла нужно коммитить, чтобы восстановить зависимости

После клонирования проекта Go подтянет нужные зависимости при сборке. Если хотим заранее скачать их в кеш, воспользуемся командой

```bash
go mod download
```

Чтобы импортировать внешнюю зависимость, нам нужно вставить в импорт установленный модуль

`main.go`
```go
import (  
    "fmt"  
  
    "github.com/ZeiZel/gomple/account"    
    // импортируем внешнюю зависимость
    "github.com/fatih/color"
)

func promptData(prompt string) string {  
    color.Cyan(prompt + ": ")  
    var res string  
    fmt.Scanln(&res)  
    return res  
}
```

![](../../_png/Pasted%20image%2020260419191346.png)

### Go mod tidy

`go mod tidy` - это крайне полезная команда, которая позволяет управлять зависимостями в проекте Go

Она: 

- Удаляет неиспользуемые пакеты (если мы вырезали их использование из кода)
- Устанавливает пакеты, которые мы используем в проекте (если мы не установили модуль, но используем его импорт в проекте, то tidy спарсит все данные и соберёт правильные зависимости)
- делит пакеты на direct (те, которые мы используем в проекте напрямую) и indirect (те, которые являются зависимостями для нашего основного используемого пакета)

`go.mod`
```go
module github.com/ZeiZel/gomple  
  
go 1.26  
  
require github.com/fatih/color v1.19.0  
  
require (  
    github.com/mattn/go-colorable v0.1.14 // indirect  
    github.com/mattn/go-isatty v0.0.20 // indirect  
    golang.org/x/sys v0.42.0 // indirect  
)
```



### Какую версию пакета мы установили

Допустим, мы и ещё одна библиотека используем `color`. Мы попросили `v1.18.0`, а ей нужна минимум `v1.19.0`. Какую из них возьмёт Go?

```bash
go list -m -versions github.com/fatih/color
go mod graph
go list -m all
```

Первой командой посмотрим доступные версии. Второй - кто от кого зависит. Третьей - что в итоге выбрали. Для одного пути модуля Go берёт самую большую из минимально затребованных версий. В нашем случае при таких двух требованиях получим `v1.19.0`, даже если вышла более новая. Этот алгоритм называется Minimal Version Selection.

`go.sum` при этом не аналог `package-lock.json`. В нём могут остаться контрольные суммы сразу нескольких версий модуля и их `go.mod`. А минимальную версию самого Go для нашего модуля задаём строкой `go` в `go.mod`.

```bash
go get github.com/fatih/color@v1.19.0
go mod tidy
go test ./...
go env GOMODCACHE
```

Последняя команда покажет общий кеш модулей. Править чужую библиотеку прямо в нём не стоит. Если нам нужно установить консольную утилиту, например `goimports`, то воспользуемся `go install golang.org/x/tools/cmd/goimports@latest`. Бинарник попадёт в `GOBIN`, по умолчанию обычно в `$GOPATH/bin`. В зависимостях менеджера паролей эта утилита не появится.

### Vendor

А как собрать приложение на машине, на которой нет интернета и пустой кеш? На машине с зависимостями выполним первые две команды и передадим вместе с проектом получившуюся директорию `vendor`.

```bash
go mod tidy
go mod vendor
go build -mod=vendor .
go test -mod=vendor ./...
```

Для запуска пишем `go run -mod=vendor .`. Если поставим флаг после точки, то он уйдёт самой программе как аргумент.

В `vendor` попали исходники нужных внешних пакетов, а в `vendor/modules.txt` - информация о модулях. Для нашего `go.mod` согласованный `vendor` подхватится и без флага. Если мы обновили `color` и получили `inconsistent vendoring`, то заново выполняем `go mod vendor`. Править `modules.txt` руками не нужно.

### Свой модуль и go.work

В калькуляторе, закладках и менеджере паролей мы каждый раз писали ввод с консоли. Давайте вынесем хотя бы вывод вопроса в отдельную библиотеку. Как её проверить, пока мы ещё ничего не запушили?

Создадим рядом с проектом два тестовых модуля. Команды выполняем из пустой директории.

```bash
mkdir prompt bookmarks
(cd prompt && go mod init example.com/prompt)
(cd bookmarks && go mod init example.com/bookmarks)
go work init ./prompt ./bookmarks
```

`prompt / prompt.go`
```go
package prompt

import "fmt"

func Ask(label string) string {
	fmt.Print(label + ": ")
	var answer string
	fmt.Scanln(&answer)
	return answer
}
```

`bookmarks / main.go`
```go
package main

import (
	"fmt"
	input "example.com/prompt"
)

func main() {
	fmt.Println(input.Ask("Введите URL"))
}
```

```bash
go run ./bookmarks
```

Теперь меняем `Ask` и сразу проверяем её в закладках. `go.work` связал два локальных модуля. Обрати внимание, что в импорте мы указали путь модуля, а обращаться к пакету решили через псевдоним `input`. Он действует только в этом файле. Можно поставить вместо него точку и вызывать `Ask` напрямую, но тогда сложно понять, откуда взялась функция.

Если работаем без workspace, то для локальной проверки можно в `bookmarks/go.mod` добавить две строки.

```mod
require example.com/prompt v0.0.0
replace example.com/prompt => ../prompt
```

`replace` здесь действует в основном модуле. У пользователя нашей библиотеки такого соседнего каталога может и не быть. Есть ещё `exclude`, которым в основном модуле можно исключить конкретную версию из выбора.

Для публикации берём реальный путь репозитория вместо `example.com/prompt`, ставим тег, убираем локальную подмену и подключаем нужную версию через `go get путь@v1.0.0`. Если сломаем совместимость и выпустим `v2`, то для обычного Go-модуля добавим `/v2` и в путь модуля, и в импорты. Проверить приложение отдельно от workspace можно из его папки через `GOWORK=off go test ./...`.

## Работа с ОС

### Запись в файл

Работа с файлами и самой операционной системой происходят через встроенный пакет `os`. 

Порядок: 

- Сначала мы создаём файл через `Create`, где на выходе получим инстанс файла и ошибку
- Далее мы записываем в него текстовый контент `WriteString`, где на выходе мы получим количество записанных байтов и ошибку (можно так же записать и байты через `Write`)
- В самом конце закрываем поток работы с файлом через `Close` (возвращает ошибку)

`files / files.go`
```go
package files  
  
import (  
    "fmt"  
    "os"
)  
  
func ReadFile(path string) {  
  
}  
  
func WriteFile(content string, name string) {  
    file, err := os.Create(name)  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    _, err = file.WriteString(content)  
  
    file.Close()  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    fmt.Println("Файл успешно записан")  
}
```

Дальше вызываем метод записи в файл

`main.go`
```Go
files.WriteFile("Это запись в файл!", "file.txt")
```

И получаем в корне проекта файл с нашим предопределённым контентом

`file.txt`
```txt
Это запись в файл!
```

### Stack frame

Stack Frame - это определённая коробка с вызовами. Каждая отдельная функция - это новый stack frame, в рамках которого происходят вызовы операций. 

В нашей небольшой функции по записи строкового контента в файл самым первым фреймом стека вызовов будет функция `main`. В ней произойдёт вызов другого фрейма - `WriteFile`. 

В новом фрейме `WriteFile` будут происходить следующие операции: 

1. Сначала выделится память под все описанные переменные (`content` с количеством памяти под тип данных string, `name`, `file` и `err`).
   ![](../../_png/Pasted%20image%2020260420121729.png)
2. Далее эти переменные будут заполняться в результате выполнения операций
   ![](../../_png/Pasted%20image%2020260420122324.png)

Потом уже происходит удаление `WriteFile` из стека и продолжают выполняться операции в функции `main`, если они есть

### Defer

Ключевое слово `defer` добавляет операцию следующей в стеке вызовов. Таким образом, мы можем отложить выполнение операции на самый конец выполнения в функции. 

Сама последовательность операций в `defer` выполняется согласно стеку LIFO

```go
func main() {
	defer fmt.Println(1)
	defer fmt.Println(2)
}
```

```bash
> go run .

2
1
```

Добавим операцию закрытия потока записи в файл в `defer` и она выполнится после выполнения всех операций в функции. 

`files / files.go`
```go
func WriteFile(content string, name string) {  
    file, err := os.Create(name)  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    defer file.Close()  
  
    _, err = file.WriteString(content)  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    fmt.Println("Файл успешно записан")  
}
```

#### В какой момент посчитается значение

Хотим вывести количество сохранённых аккаунтов перед выходом из функции.

```go
func save() {
	count := 0
	defer fmt.Println("Сохранено", count)
	count++
}
```

Получим `Сохранено 0`. Вызов отложился, но аргументы мы передали сразу. Заменим одну строчку на `defer func() { fmt.Println("Сохранено", count) }()` и получим 1. Тут мы отложили вызов функции, которая сама прочитает `count` в конце.

Если открываем 100 файлов в цикле и тут же делаем `defer file.Close()`, то к сотой итерации можем получить 100 открытых файлов. Достаточно вынести работу с одним файлом в отдельную функцию. Её `defer` выполнится на каждой итерации при выходе из неё. Ставим его только после проверки ошибки открытия. При вызове `os.Exit` отложенные функции не выполнятся.

#### Как дописать в файл

Допустим, нам нужно сохранить время добавления аккаунта. Добавили второй аккаунт, открываем файл, а там только одна запись. Дело в том, что `os.Create` при открытии существующего файла обнуляет его.

`files / history.go`
```go
package files

import (
	"errors"
	"os"
	"time"
)

func LogCreation(path string) (err error) {
	file, err := os.OpenFile(path, os.O_WRONLY|os.O_CREATE|os.O_APPEND, 0o600)
	if err != nil {
		return err
	}
	defer func() {
		err = errors.Join(err, file.Close())
	}()

	_, err = file.WriteString(time.Now().Format(time.RFC3339) + "\n")
	return err
}
```

Вот где нам пригодился [[#Побитовые операции и iota|побитовый ИЛИ]]. Открываем на запись, создаём при отсутствии файла и каждую запись добавляем в конец. Для чтения есть `O_RDONLY`, для чтения и записи - `O_RDWR`. `O_TRUNC` очистит файл, а `O_CREATE|O_EXCL` позволит создать его только в том случае, если такого ещё нет.

`0o600` - восьмеричная запись прав. На Unix у владельца чтение и запись, у остальных нет доступа. С `0o644` остальные смогут читать. Права применяются при создании с учётом `umask`. Уже существующему файлу они права не поменяют.

Почему мы дали имя возвращаемой ошибке? Сначала в `err` попадёт результат записи. Дальше перед выходом из функции мы к нему добавим ошибку закрытия файла. `errors.Join` пропускает `nil`, поэтому при двух успешных операциях вернём `nil`. В историю пишем только время, без логинов и паролей.

А если захотим положить файл в отдельную папку, то `O_CREATE` нам эту папку не создаст. Проверим запись, не затрагивая настоящее хранилище.

```go
func tryHistory() error {
	dir, err := os.MkdirTemp("", "bookmarks-")
	if err != nil {
		return err
	}
	defer os.RemoveAll(dir)
	path := filepath.Join(dir, "logs", "history.txt")
	if err := os.MkdirAll(filepath.Dir(path), 0o700); err != nil {
		return err
	}
	if err := LogCreation(path); err != nil {
		return err
	}
	return LogCreation(path)
}
```

`path/filepath` сам подставит нужные разделители. Временную папку мы создали специально для этой проверки и после неё целиком удалили. Для удаления одного файла есть `os.Remove(path)`.

А для небольшого файла целиком есть `os.WriteFile(path, data, 0o600)`. В хранилище паролей при сбое посередине такой записи мы рискуем потерять предыдущую версию. На Unix можно сначала записать данные во временный файл в той же директории, проверить запись и закрытие, затем заменить старый файл через `os.Rename`. При ошибке удаляем временный файл.

### Чтение из файла

Чтобы читать файл, мы можем воспользоваться двумя функциями:

- `Open` - открываем файл и читаем его порционно. Первым аргументом получаем `file` и работаем с байтами
- `ReadFile` - читаем файл полностью (сразу грузим весь в память)

`files / files.go`
```Go
func ReadFile(path string) (string, error) {
    data, err := os.ReadFile(path)

    if err != nil {
       return "", err

    }

    fmt.Println(data)
    fmt.Println(string(data))

    return string(data), nil
}
```

```bash
go run .

Файл успешно записан

[208 173 209 130 208 190 32 208 183 208 176 208 191 208 184 209 129 209 140 32 208 178 32 209 132 208 176 208 185 208 187 33]

Это запись в файл!
```

### Struct tags

Структурные теги позволяют нам указать мета-информацию для типов. Мы можем ими воспользоваться, чтобы сказать другим пакетам, как нужно обрабатывать данные в структуре. Например, мы можем подсказать парсеру, какое поле и как должно выглядеть при переводе в JSON и чтении из него.

`reflect` - это встроенная библиотека, которая позволяет работать с типами в рантайме.

`account / account.go`
```Go
type Account struct {  
					// указываем теги `ключ1:"значение1" ключ2:"значение2"`
    login    string `json:"login" xml:"login_data"`  
    password string `json:"password"`  
    url      string `json:"url"`  
}

func NewAccountWithTS(login, password, urlString string) (*accountWithTS, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := accountWithTS{  
       createdAt: time.Now(),  
       updatedAt: time.Now(),  
       Account: Account{  
          login:    login,  
          password: password,  
          url:      urlString,  
       },  
    }  
  
	// получаем мета теги
    field, isExist := reflect.TypeOf(newAcc).FieldByName("login")  
    fmt.Println(string(field.Tag), isExist)  
  
    if newAcc.password == "" {  
       newAcc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}
```

```bash
Введите логин: 
asdasd
Введите пароль: 
asfqwc
Введите URL: 
https://asd.com

json:"login" xml:"login_data" true

{asdasd asfqwc https://asd.com}
```

### Сохранение JSON

Доработаем метод записи в файл. Контент нам нужно принимать в виде массива байт. Запись контента происходит через функцию `Write`

`files / files.go`
```go
// на вход - массив байт с контентом и name - путь к файлу
func WriteFile(content []byte, name string) {  
    file, err := os.Create(name)  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    defer file.Close()  
  
    _, err = file.Write(content)  
  
    if err != nil {  
       fmt.Println(err)  
       return  
    }  
  
    fmt.Println("Файл успешно записан")  
}
```

Назовём все функции в PascalCase, так как их нужно будет использовать вне пакета. Поля структуры мы так же будем использовать вне, поэтому их тоже переводим в PascalCase и вешаем на них теги `json`, чтобы парсер мог их перевести

`account / account.go`
```Go
package account  
  
import (  
    "encoding/json"  
    "errors"    
    "fmt"    
    "math/rand/v2"    
    "net/url"    
    "time"
)  
  
type Account struct {  
    Login     string    `json:"login" xml:"login_data"`  
    Password  string    `json:"password"`  
    Url       string    `json:"url"`  
    CreatedAt time.Time `json:"createdAt"`  
    UpdatedAt time.Time `json:"updatedAt"`  
}  
  
func (acc Account) OutputPassword() {  
    fmt.Println(acc)  
}  

// переводим структуру в байты для записи
func (acc Account) ToBytes() ([]byte, error) {  
    file, err := json.Marshal(acc)  
  
    if err != nil {  
       return nil, err  
    }  
  
    return file, nil  
}  
  
var letterRunes = []rune("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890-*!")  
  
func (acc *Account) generatePassword(n int) {  
    res := make([]rune, n)  
  
    for i := range res {  
       res[i] = letterRunes[rand.IntN(len(letterRunes))]  
    }  
  
    acc.Password = string(res)  
}  
  
func NewAccount(login, password, urlString string) (*Account, error) {  
    if login == "" {  
       return nil, errors.New("login required")  
    }  
  
    _, err := url.ParseRequestURI(urlString)  
  
    if err != nil {  
       return nil, errors.New("failed parse URL")  
    }  
  
    newAcc := Account{  
       Login:     login,  
       Password:  password,  
       Url:       urlString,  
       CreatedAt: time.Now(),  
       UpdatedAt: time.Now(),  
    }  
  
    if newAcc.Password == "" {  
       newAcc.generatePassword(12)  
    }  
  
    return &newAcc, nil  
}
```

Далее в родительской функции выносим отдельную функцию `createAccount`, которая будет отвечать за полный процесс создания и записи аккаунта. 

`main.go`
```Go
package main  
  
import (  
    "fmt"  
  
    "github.com/ZeiZel/gomple/account"    
    "github.com/ZeiZel/gomple/files"    
    "github.com/fatih/color"
)  
  
func main() {  
    createAccount()  
}  
  
func createAccount() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := account.NewAccount(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
	// переводим аккаунт в байты
    file, err := userAccount.ToBytes()  
  
    if err != nil {  
       fmt.Println(err)  
    }  
  
	// записываем аккаунт в файл
    files.WriteFile(file, "data.json")  
}  
  
func promptData(prompt string) string {  
    color.Cyan(prompt + ": ")  
    var res string  
    fmt.Scanln(&res)  
    return res  
}
```

Запускаем программу

```bash
> go run .

Введите логин: 
olegov@asd.ru
Введите пароль:    
Введите URL: 
https://some.com
Файл успешно записан
```

И на выходе мы получим сгенерированный файл

`data.json`
```JSON
{"login":"olegov@asd.ru","password":"4pWU4rqFRXMF","url":"https://some.com","createdAt":"2026-04-20T18:05:14.008917+03:00","updatedAt":"2026-04-20T18:05:14.008917+03:00"}
```

#### Меню выбора

Добавим меню для выбора операции, которую будет реализовывать приложение 

`main.go`
```Go
package main  
  
import (  
    "fmt"  
  
    "github.com/ZeiZel/gomple/account"    "github.com/ZeiZel/gomple/files"    "github.com/fatih/color")  
  
func main() {  
    fmt.Println("__Менеджер паролей__")  
      
Menu:  
    for {  
       variant := getMenu()  
       switch variant {  
       case 1:  
          createAccount()  
       case 2:  
          findAccount()  
       case 3:  
          deleteAccount()  
       default:  
          break Menu  
       }  
    }  
  
}  
  
func getMenu() int {  
    var variant int  
    fmt.Println("Выберите вариант:")  
    fmt.Println("1. Создать аккаунт")  
    fmt.Println("2. Найти аккаунт")  
    fmt.Println("3. Удалить аккаунт")  
    fmt.Println("4. Выход")  
    fmt.Scan(&variant)  
    return variant  
}  
  
func findAccount() {  
  
}  
  
func deleteAccount() {  
  
}  
  
func createAccount() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := account.NewAccount(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    file, err := userAccount.ToBytes()  
  
    if err != nil {  
       fmt.Println(err)  
    }  
  
    files.WriteFile(file, "data.json")  
}  
  
func promptData(prompt string) string {  
    color.Cyan(prompt + ": ")  
    var res string  
    fmt.Scanln(&res)  
    return res  
}
```

### Slice struct

В рамках приложения, нам нужно реализовать возможность работать с массивом значений аккаунта. Для этого нам понадобится возможность работы со слайсами структур

Для начала создадим отдельный файл в пакете `account`, который будет отвечать за работу с хранилищем. Это будет его зоной ответственности.

Пакет `json` отвечает за работу с JSON. Функция `Marshal` переводит объекты Go в JSON. 

`account / vault.go`
```Go
package account  
  
import (  
    "encoding/json"  
    "time")  
  
// хранилище будет представлять собой массив структур аккаунта
type Vault struct {  
    Accounts  []Account `json:"accounts"`  
    UpdatedAt time.Time `json:"updatedAt"`  
}  

// создаём новое хранилище
func NewVault() *Vault {  
    return &Vault{  
       Accounts:  []Account{},  
       UpdatedAt: time.Now(),  
    }  
}  
  
// добавление аккаунта в хранилище
func (vault *Vault) AddAccount(acc Account) {  
	// добавляем новый аккаунт
    vault.Accounts = append(vault.Accounts, acc)  
    // актуализируем время обновления
    vault.UpdatedAt = time.Now()  
}  
  
// переносим сюда перевод в байты
func (acc Vault) ToBytes() ([]byte, error) {  
	// переводим структуру в JSON через Marshal
    file, err := json.Marshal(acc)  
  
    if err != nil {  
       return nil, err  
    }  
  
    return file, nil  
}
```

Затем в `createAccount` инстанциируем работу с хранилищем и переходим на запись через него

`main.go`
```Go
func createAccount() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := account.NewAccount(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    vault := account.NewVault()  
    vault.AddAccount(*userAccount)  
    file, err := vault.ToBytes()  
  
    if err != nil {  
       fmt.Println(err)  
    }  
  
    files.WriteFile(file, "data.json")  
}
```

Добавляем аккаунт через приложение

```bash
go run .
__Менеджер паролей__
Выберите вариант:
1. Создать аккаунт
2. Найти аккаунт
3. Удалить аккаунт
4. Выход
1
Введите логин: 
asdasff
Введите пароль: 

Введите URL: 
https://asdf.com
Файл успешно записан
```

И получается такая запись

`data.json`
```JSON
{  
  "accounts": [  
    {  
      "login": "asdasff",  
      "password": "-JaOjaFVW*hl",  
      "url": "https://asdf.com",  
      "createdAt": "2026-04-21T18:34:50.049708+03:00",  
      "updatedAt": "2026-04-21T18:34:50.049708+03:00"  
    }  
  ],  
  "updatedAt": "2026-04-21T18:34:50.049713+03:00"  
}
```

### Чтение JSON

Реализуем метод для чтения файлов на базе возврата байт

`files / files.go`
```Go
func ReadFile(name string) ([]byte, error) {  
    data, err := os.ReadFile(name)  
  
    if err != nil {  
       return nil, err  
  
    }  
  
    return data, nil  
}
```

В хранилище будем проверять существование файла с данными и через `Unmarshal` переводить JSON структуру в объекты Go и потом использовать этот список

`account / vault.go`
```Go
func NewVault() *Vault {  
    data, err := os.ReadFile("data.json")  
  
    if err != nil {  
       return &Vault{  
          Accounts:  []Account{},  
          UpdatedAt: time.Now(),  
       }  
    }  
  
    var vault Vault  
    err = json.Unmarshal(data, &vault)  
  
    if err != nil {  
       color.Red(err.Error())  
    }  
  
    return &vault  
}
```

Далее в `createAccount` сократим запись и будем просто инстанциировать хранилище и передавать туда новый аккаунт пользователя

`main.go`
```Go
func createAccount() {  
    login := promptData("Введите логин")  
    password := promptData("Введите пароль")  
    url := promptData("Введите URL")  
  
    userAccount, err := account.NewAccount(login, password, url)  
  
    if err != nil {  
       fmt.Println(err)  
  
       return  
    }  
  
    vault := account.NewVault()  
    vault.AddAccount(*userAccount)  
}
```

Записываем новый аккаунт в хранилище

```bash
go run .
__Менеджер паролей__
Выберите вариант:
1. Создать аккаунт
2. Найти аккаунт
3. Удалить аккаунт
4. Выход
1 
Введите логин: 
b.sd
Введите пароль: 

Введите URL: 
https://b.com
Файл успешно записан
```

Теперь появился новый аккаунт

`data.json`
```JSON
{  
  "accounts": [  
    {  
      "login": "asdasff",  
      "password": "-JaOjaFVW*hl",  
      "url": "https://asdf.com",  
      "createdAt": "2026-04-21T18:34:50.049708+03:00",  
      "updatedAt": "2026-04-21T18:34:50.049708+03:00"  
    },  
    {  
      "login": "b.sd",  
      "password": "cJncCLl9Bx2t",  
      "url": "https://b.com",  
      "createdAt": "2026-04-21T19:43:22.334711+03:00",  
      "updatedAt": "2026-04-21T19:43:22.334711+03:00"  
    }  
  ],  
  "updatedAt": "2026-04-21T19:43:22.33651+03:00"  
}
```

#### Зачем нам reflect.ValueOf

Помним, что в [[#Struct tags]] мы достали тег даже у приватного поля `login`? А почему при этом `encoding/json` само поле не сохраняло?

Попробуем написать маленькую часть такого обработчика. Допустим, после импорта нам нужно убрать пробелы у поля с тегом `json:"login"`. Название поля в Go пользователь библиотеки может выбрать любое.

```go
type ImportAccount struct {
	UserName string `json:"login"`
}

acc := ImportAccount{UserName: "  zeizel  "}
v := reflect.ValueOf(acc)
fmt.Println(v.Type(), v.Kind())     // main.ImportAccount struct
fmt.Println(v.Field(0).CanSet())    // false
fmt.Println(reflect.ValueOf(&acc).Elem().Field(0).CanSet()) // true
```

`TypeOf` даёт конкретный тип, `Kind` - что это вообще за данные. Например, у двух разных структур будет один и тот же `Kind`. А через `ValueOf` мы добрались до самого значения. В первый раз передали копию, во второй - указатель и через `Elem` перешли к исходной структуре.

```go
func trimLogin(dst any) error {
	v := reflect.ValueOf(dst)
	if v.Kind() != reflect.Pointer || v.IsNil() {
		return errors.New("передайте указатель")
	}
	v = v.Elem()
	if v.Kind() != reflect.Struct {
		return errors.New("ожидали структуру")
	}
	for i := 0; i < v.NumField(); i++ {
		tag := v.Type().Field(i).Tag.Get("json")
		name, _, _ := strings.Cut(tag, ",")
		if name != "login" {
			continue
		}
		field := v.Field(i)
		if field.Kind() != reflect.String || !field.CanSet() {
			return errors.New("не можем изменить логин")
		}
		field.SetString(strings.TrimSpace(field.String()))
		return nil
	}
	return errors.New("нет поля с тегом login")
}
```

Теперь `trimLogin(&acc)` изменит `UserName` на `"zeizel"`. Переименуем его в `userName` и получим ошибку. Тег виден, но поле не экспортируется. Перед получением значения через `field.Interface()` есть аналогичная проверка `field.CanInterface()`.

У `reflect.ValueOf(nil)` проверка `IsValid()` вернёт `false`. Здесь это значение отсеется уже в первой проверке, так как его `Kind` будет `reflect.Invalid`.

Если убрать проверки и вызвать `NumField` у строки или `SetString` у недоступного поля, получим панику уже в рантайме. Для своего `Account` проще обратиться к `acc.Login` напрямую. Здесь мы специально разобрали только поля верхнего уровня, чтобы понять, что за нас делает библиотека.

#### Поиск пароля

Сначала дополним вывод этого аккаунта дополнительной информацией

`account / account.go`
```Go
func (acc *Account) Output() {
	color.Cyan(acc.Login)
	color.Cyan(acc.Password)
	color.Cyan(acc.Url)
}
```

Далее добавим в хранилище функцию, которая будет искать аккаунт по введённому url. Возвращать мы будем список аккаунтов, так как под один url может быть сразу несколько разных паролей.

`account / vault.go`
```Go
func (vault *Vault) FindAccountsByUrl(url string) []Account {
	var accounts []Account
	
	// проходимся по слайсу аккаунтов
	for _, account := range vault.Accounts {
		// Contains проверяет, включена ли строка в другую строку
		isMatched := strings.Contains(account.Url, url)
		
		if isMatched {
			accounts = append(accounts, account)
		}
	}
	
	return accounts
}
```

Далее в `main` перенесём создание хранилища. Доработаем функцию `findAccount`, в которой сначала получим url от пользователя, а потом будем искать по хранилищу аккаунты. 

`main.go`
```Go
package main

import (
	"fmt"

	"github.com/ZeiZel/gomple/account"

	"github.com/fatih/color"
)

func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault()
Menu:
	for {
		variant := getMenu()
		switch variant {
		case 1:
			createAccount(vault)
		case 2:
			findAccount(vault)
		case 3:
			deleteAccount()
		default:
			break Menu
		}
	}

}

func getMenu() int {
	var variant int
	fmt.Println("Выберите вариант:")
	fmt.Println("1. Создать аккаунт")
	fmt.Println("2. Найти аккаунт")
	fmt.Println("3. Удалить аккаунт")
	fmt.Println("4. Выход")
	fmt.Scan(&variant)
	return variant
}

func findAccount(vault *account.Vault) {
	url := promptData("Введите URL для поиска")
	
	accounts := vault.FindAccountsByUrl(url)
	
	if len(accounts) == 0 {
		color.Red("Аккаунтов не найдено")
	}
	
	for _, account := range accounts {
		account.Output()
	}
}

func deleteAccount() {

}

func createAccount(vault *account.Vault) {
	login := promptData("Введите логин")
	password := promptData("Введите пароль")
	url := promptData("Введите URL")
	myAccount, err := account.NewAccount(login, password, url)
	if err != nil {
		fmt.Println("Неверный формат URL или Логин")
		return
	}
	vault.AddAccount(*myAccount)
}

func promptData(prompt string) string {
	fmt.Print(prompt + ": ")
	var res string
	fmt.Scanln(&res)
	return res
}
```

#### Работа со строками

Попробуем найти аккаунт по `go.dev`. А что вернёт наш `Contains`, если в хранилище есть `https://example.com/go.dev`? Тоже `true`. Для поиска по части строки это нормально. Для поиска именно по домену придётся сначала разобрать URL.

```go
func sameHost(raw, query string) bool {
	u, err := url.Parse(strings.TrimSpace(raw))
	if err != nil || u.Hostname() == "" {
		return false
	}
	return strings.EqualFold(u.Hostname(), strings.TrimSpace(query))
}
```

```go
fmt.Println(sameHost("https://GO.dev:443/doc", " go.dev ")) // true
fmt.Println(sameHost("https://example.com/go.dev", "go.dev")) // false
```

`url` здесь из `net/url`. Внутри `FindAccountsByUrl` вместо `strings.Contains(account.Url, url)` можно вызвать `sameHost(account.Url, url)`, если пользователь вводит именно домен. `EqualFold` сравнивает без учёта регистра. Приводить через `ToLower` весь URL опасно, так как `/Go` и `/go` могут указывать на разные страницы. `ToUpper` и `ToLower` работают с Unicode без настройки под конкретную локаль.

А теперь допустим, что мы импортировали аккаунты из текстового файла и хотим подготовить список адресов для вывода.

```go
line := "sites = https://test.dev, https://go.dev"
key, value, ok := strings.Cut(line, "=")
if ok && strings.TrimSpace(key) == "sites" {
	var result []string
	for _, item := range strings.Split(value, ",") {
		site := strings.TrimSpace(item)
		result = append(result, strings.TrimPrefix(site, "https://"))
	}
	fmt.Println(strings.Join(result, " | ")) // test.dev | go.dev
}
```

Зачем `TrimPrefix`, если есть `TrimLeft`? Выполним `strings.TrimLeft("https://test.dev", "https://")`. Получим `est.dev`. Каждую следующую руну Go проверял на вхождение в набор `h`, `t`, `p`, `s`, `:`, `/` и заодно съел первую `t` у домена. `TrimRight` и `Trim` делают то же справа и с обеих сторон. Целиком окончание убирает `TrimSuffix`.

Если разделителем может быть и таб, и несколько пробелов, то `strings.Fields("go.dev \t example.com")` вернёт сразу два адреса. У `Split` разделитель точный, поэтому при повторении пробела получим ещё и пустые элементы.

А если мы не знаем заранее, сколько строк нужно склеить, то вместо `+=` в цикле можно собирать их в `strings.Builder`.

```go
var list strings.Builder
clean := strings.NewReplacer("\n", " ", "\t", " ")
for _, acc := range vault.Accounts {
	fmt.Fprintln(&list, clean.Replace(acc.Url))
}
fmt.Print(list.String())
```

Если форматировать ничего не нужно, у `Builder` есть свои методы `WriteString` и `WriteByte`. После первой записи не копируем `Builder` по значению. В функцию для заполнения передаём `&list`. Для одной замены есть `strings.Replace(s, old, new, 1)`, для всех - `strings.ReplaceAll`. Количество вхождений посчитает `strings.Count`.

#### Удаление пароля

Теперь нужно реализовать удаление аккаунта по URL. Для этого так же нужно будет доработать хранилище и добавить в него новый метод. 

Сначала вынесем переиспользуемую логику записи хранилища в файл через `save`. Это будет метод, инкапсулированный только в этом пакете `account` и он будет работать только с `vault`. 
`AddAccount` почти полностью переедет на `save`. 

В функции `DeleteAccountByUrl` мы так же добавим логику поиска аккаунта, но тут мы уже будем не удалять, а собирать новый слайс Accounts из всех элементов, которые НЕ совпадают по условию и потом этот список сохраним в хранилище через `save`.

`accounts / vault.go`
```Go
func (vault *Vault) DeleteAccountByUrl(url string) bool {
	var accounts []Account
	
	isDeleted := false
	
	for _, account := range vault.Accounts {
		isMatched := strings.Contains(account.Url, url)
		
		if !isMatched {
			accounts = append(accounts, account)
			continue
		}
		
		isDeleted = true
	}
	
	vault.Accounts = accounts
	
	vault.save()
	
	return isDeleted
}

// добавление аккаунта
func (vault *Vault) AddAccount(acc Account) {
	vault.Accounts = append(vault.Accounts, acc)
	vault.save()
}


// переиспользуемый метод для сохранения обновлённого состояния хранилища
func (vault *Vault) save() {
	vault.UpdatedAt = time.Now()
	data, err := vault.ToBytes()
	if err != nil {
		color.Red("Не удалось перобразовать")
	}
	files.WriteFile(data, "data.json")
}
```

Далее имплементируем новую логику в `main` функцию

`main.go`
```Go
func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault()
Menu:
	for {
		variant := getMenu()
		switch variant {
		case 1:
			createAccount(vault)
		case 2:
			findAccount(vault)
		case 3:
			deleteAccount(vault)
		default:
			break Menu
		}
	}

}

func deleteAccount(vault *account.Vault) {
	url := promptData("Введите URL для поиска")
	
	isDeleted := vault.DeleteAccountByUrl(url)
	
	if isDeleted {
		color.Green("Удалено")
	} else {
		color.Red("Не найдено")
	}
}
```

И теперь наше финальное приложение может: сохранить, найти и удалить нужный нам аккаунт

```bash
> go run .

__Менеджер паролей__
Выберите вариант:
1. Создать аккаунт
2. Найти аккаунт
3. Удалить аккаунт
4. Выход
1
Введите логин: 
geleoroner
Введите пароль: 

Введите URL: 
https://gel.com
Файл успешно записан
Выберите вариант:
1. Создать аккаунт
2. Найти аккаунт
3. Удалить аккаунт
4. Выход
2
Введите URL для поиска: 
gel
geleoroner
o!0qV3QvqjaQ
https://gel.com
Выберите вариант:                                                                                                                                                             
5. Создать аккаунт
6. Найти аккаунт
7. Удалить аккаунт
8. Выход
3
Введите URL для поиска: 
gel                                                                                                                                                                           
Файл успешно записан
Удалено
Выберите вариант:                                                                                                                                                             
9. Создать аккаунт
10. Найти аккаунт
11. Удалить аккаунт
12. Выход
2
Введите URL для поиска: 
gel                                                                                                                                                                           
Аккаунтов не найдено
Выберите вариант:                                                                                                                                                             
13. Создать аккаунт
14. Найти аккаунт
15. Удалить аккаунт
16. Выход
```



## Интерфейсы

### Изменение files

Когда мы будем расширять приложение, мы столкнёмся с той проблемой, что писать и читать мы будем из многих источников. Нам нужно будет уметь записывать в файл, в облако, в любой другой вид хранилища и так же нужно будет уметь из них читать. Сейчас мы жёстко зависимы от чтения и записи в один файл. 

Поэтому для начала создадим первый инстанс источника данных - JSON DataBase

`files / files.go`
```Go
package files

import (
	"fmt"
	"os"
)

type JsonDb struct {
	filename string
}

func NewJsonDb(name string) *JsonDb {
	return &JsonDb{
		filename: name,
	}
}

func (db *JsonDb) Read() ([]byte, error) {
	data, err := os.ReadFile(db.filename)
	// ...
}

func (db *JsonDb) Write(content []byte) {
	file, err := os.Create(db.filename)
	// ...
}
```

И применим её в хранилище

`account / vault.go`
```Go
package account  
  
import (  
    "encoding/json"  
    "strings"    "time"  
    "github.com/ZeiZel/gomple/files"    "github.com/fatih/color")  
  
type Vault struct {  
    Accounts  []Account `json:"accounts"`  
    UpdatedAt time.Time `json:"updatedAt"`  
}  
  
func NewVault() *Vault {  
    db := files.NewJsonDb("data.json")  
    file, err := db.Read()  
    // ...
}  
  
func (vault *Vault) save() {  
    // ...
  
    db := files.NewJsonDb("data.json")  
    db.Write(data)  
}
```

### Внедрение зависимостей

Внедрение зависимостей - это подход, при котором мы определяем базовую структуру объекта и по этому контракту внедряем один объект в другой. 
Таким образом мы можем создать структуру, которая принимает в себя сущность, работающую с базой данных Mongo, и передать её в Vault. Так же создать сущность, которая работает с облачной БД, и так же внедрить её в другой инстанс Vault. Но обязательным условием для сущностей, которые мы передадим в Vault, чтобы они имели одинаковые методы для функционирования (например, `Read` и `Write`).

Нашей целью будет создание Vault, который будет получать на вход объект базы и использовать его как зависимость

`account / vault.go`
```Go
package account

import (
	"demo/password/files"
	"encoding/json"
	"strings"
	"time"

	"github.com/fatih/color"
)

type Vault struct {
	Accounts  []Account `json:"accounts"`
	UpdatedAt time.Time `json:"updatedAt"`
}

// новая структура - хранилище с базой
type VaultWithDb struct {
	Vault
	db files.JsonDb
}

// контруктор будет возвращать новый VaultWithDb и на вход получать зависимость в виде нужной базы
func NewVault(db *files.JsonDb) *VaultWithDb {
	file, err := db.Read()
	
	if err != nil {
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			// внедряем базу
			db: *db,
		}
	}
	
	var vault Vault
	err = json.Unmarshal(file, &vault)
	
	if err != nil {
		color.Red("Не удалось разобрать файл data.json")
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db: *db,
		}
	}
	
	// создаём новый инстанс хранилища с БД из полученного vault файла 
	return &VaultWithDb{
		Vault: vault,
		db:    *db,
	}
}

// зависимость от нового Vault
func (vault *VaultWithDb) DeleteAccountByUrl(url string) bool {
	var accounts []Account
	isDeleted := false
	for _, account := range vault.Accounts {
		isMatched := strings.Contains(account.Url, url)
		if !isMatched {
			accounts = append(accounts, account)
			continue
		}
		isDeleted = true
	}
	vault.Accounts = accounts
	vault.save()
	return isDeleted
}

// зависимость от нового Vault
func (vault *VaultWithDb) FindAccountsByUrl(url string) []Account {
	var accounts []Account
	for _, account := range vault.Accounts {
		isMatched := strings.Contains(account.Url, url)
		if isMatched {
			accounts = append(accounts, account)
		}
	}
	return accounts
}

// зависимость от нового Vault
func (vault *VaultWithDb) AddAccount(acc Account) {
	vault.Accounts = append(vault.Accounts, acc)
	vault.save()
}

// остаётся работать с Vault, так как сохраняем мы только данные хранилища
func (vault *Vault) ToBytes() ([]byte, error) {
	file, err := json.Marshal(vault)
	if err != nil {
		return nil, err
	}
	return file, nil
}

// зависимость от нового Vault
func (vault *VaultWithDb) save() {
	vault.UpdatedAt = time.Now()
	
	// переводим данные через внедрённый Vault
	data, err := vault.Vault.ToBytes()
	
	if err != nil {
		color.Red("Не удалось перобразовать")
	}
	
	// сохраняем данные через внедрённый db
	vault.db.Write(data)
}
```

И далее нам остаётся только внедрить зависимость от внешней структуры базы 

`main.go`
```go
package main  
  
import (  
    "fmt"  
  
    "github.com/ZeiZel/gomple/account"    
    "github.com/ZeiZel/gomple/files"    
    "github.com/fatih/color"
)  
  
func main() {  
    fmt.Println("__Менеджер паролей__")  
  
    db := files.NewJsonDb("data.json")  
    vault := account.NewVault(db)  
  
Menu:  
    for {  
       variant := getMenu()  
       switch variant {  
       case 1:  
          createAccount(vault)  
       case 2:  
          findAccount(vault)  
       case 3:  
          deleteAccount(vault)  
       default:  
          break Menu  
       }  
    }  
  
}

func findAccount(vault *account.VaultWithDb) {
		// ..
}

func deleteAccount(vault *account.VaultWithDb) {
		// ..
}

func createAccount(vault *account.VaultWithDb) {
	// ..
}
```

### Второй провайдер

Далее создадим второй провайдер данных - облачная база данных. Она будет иметь ровно такие же методы `Read` и `Write`, как и уже существующая JSON DB

`cloud/cloud.go`
```Go
package cloud

type CloudDb struct {
	url string
}

func NewCloudDb(url string) *CloudDb {
	return &CloudDb{
		url: url,
	}
}

func (db *CloudDb) Read() ([]byte, error) {
	return []byte{}, nil
}

func (db *CloudDb) Write(content []byte) {
}
```

Однако тут мы уже сталкиваемся с проблемой, что мы не можем имплементировать одновременно и эту CloudDb, и JsonDb. У нас есть возможность явно описать только одину из этих структур в качестве зависимости

### Создание интерфейса

Интерфейс - это абстрактная единица, которая позволяет нам описать принимаемую структуру просто описывая типы без конкретной реализации.

`account / vault.go`
```Go
package account

import (
	"encoding/json"
	"strings"
	"time"

	"github.com/fatih/color"
)


// интерфейс базы даннх
type Db interface {
	// можно записать интерфейс с именем переменной 
	Read() (arg []byte, err error)
	// и без имени переменной - просто передав типы
	Write([]byte) // после () пишем возврат функции
}

type Vault struct {
	Accounts  []Account `json:"accounts"`
	UpdatedAt time.Time `json:"updatedAt"`
}

type VaultWithDb struct {
	Vault
	// принимаем интерфейс
	db Db
}

// конструктор принимает интерфейс, но не в виде указателя
func NewVault(db Db) *VaultWithDb {
	file, err := db.Read()
	if err != nil {
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db: db,
		}
	}
	var vault Vault
	err = json.Unmarshal(file, &vault)
	if err != nil {
		color.Red("Не удалось разобрать файл data.json")
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db: db,
		}
	}
	return &VaultWithDb{
		Vault: vault,
		db:    db,
	}
}
```

И далее мы можем передать сюда любой из ранее созданных провайдеров, так как они соответствуют требуемуму интефрейсу 

`main.go`
```Go
func main() {
	fmt.Println("__Менеджер паролей__")
	// vault := account.NewVault(files.NewJsonDb("data.json"))
	vault := account.NewVault(cloud.NewCloudDb("https://a.ru"))
```

### Встроенный интерфейс

Так же мы можем разбивать большие интерфейсы на отдельные части, чтобы объединять их или переиспользовать в отдельных участках

`account / vault.go`
```Go
package account

import (
	"encoding/json"
	"strings"
	"time"

	"github.com/fatih/color"
)

// интерфейс для чтения
type ByteReader interface {
	Read() ([]byte, error)
}

// интерфейс для записи
type ByteWriter interface {
	Write([]byte)
}

// применение embedded интерфейсов и составление одного
type Db interface {
	ByteReader // эти интерфейсы вставит все свои описанные методы
	ByteWriter
}

type Vault struct {
	Accounts  []Account `json:"accounts"`
	UpdatedAt time.Time `json:"updatedAt"`
}

type VaultWithDb struct {
	Vault
	db Db
}
```

#### Почему JsonDb не подходит под Db

Мы же только что передали `files.NewJsonDb("data.json")` в `NewVault` и всё сработало. Давайте теперь уберём конструктор и попробуем передать саму структуру.

`main.go`
```go
db := files.JsonDb{}
db.Read() // метод вызвать можем
account.NewVault(db)
```

```text
files.JsonDb does not implement account.Db (method Read has pointer receiver)
```

Смотрим на описание метода. Там указано `func (db *JsonDb) Read()`. При вызове `db.Read()` Go смог взять адрес переменной и сделать `(&db).Read()`. Для присваивания в интерфейс такой подстановки нет. В набор методов `JsonDb` попали только методы с получателем `JsonDb`, а в `*JsonDb` попали и те, и другие.

Поэтому и передавали указатель. Давайте сразу проверим при сборке, под какие интерфейсы подходит наша база. Разместим проверки в пакете `main`, который уже импортирует оба пакета.

```go
var _ account.ByteReader = (*files.JsonDb)(nil)
var _ account.ByteWriter = (*files.JsonDb)(nil)
var _ account.Db = (*files.JsonDb)(nil)
```

Создавать файл для этого не пришлось. Если завтра поменяем сигнатуру `Write`, то компилятор сразу укажет на вторую и третью строчки. Функции, которая только загружает аккаунты, достаточно принимать `ByteReader`. Тогда для её теста нам даже не придётся реализовывать `Write`.

#### Почему nil не равен nil

```go
var file *files.JsonDb
var db account.Db
fmt.Println(file == nil, db == nil) // true true

db = file
fmt.Println(file == nil, db == nil) // true false
fmt.Printf("%T %v\n", db, db)       // *files.JsonDb <nil>
```

В интерфейсе у нас теперь есть конкретный тип `*files.JsonDb` и значение этого типа `nil`. Проверку `db != nil` мы пройдём, но при обращении внутри `Read` к `db.filename` упадём. Если из функции с результатом `account.Db` хотим вернуть отсутствие базы, возвращаем явно `nil`. Ровно в эту же ситуацию можно попасть со своим типом ошибки и результатом `error`.

### Any тип

Для того чтобы обозначить, что функция принимает любой тип, мы должны описать принимаемое значение, как `interface{}` или его более простым и быстрым алиасом `any`. 

`any` используется всегда, когда мы не знаем, какой тип данных мы получим. Например `fmt.Print` принимает в себя `any`

Реализуем функцию, которая будет выводить ошибку

`output / errors.go`
```Go
package output

func PrintError(value any) {
	// color.Red(value)
}
```

И теперь в созданную функцию мы можем передать любой тип данных

`main.go`
```Go
import (
	"github.com/ZeiZel/gomple/output"
	"fmt"

	"github.com/fatih/color"
)

func main() {
	output.PrintError(1)
	output.PrintError("sd")
```

### Type switch

Механизм сужения типов в Go можно реализовать за счёт использования switch-case + типа из значения. 

С помощью конструкции `value.(type)`, мы получаем из значения его тип. Таким образом, мы можем пройтись по switch-case со значениями типов и выполнить определённую логику. 

Важно учесть, что конструкция `t := value.(type)` работает только в рамках switch

`output / errors.go`
```Go
package output

import "github.com/fatih/color"

func PrintError(value any) {
	switch t := value.(type) {
	case string:
		color.Red(t)
	case int:
		color.Red("Код ошибки: %d", t)
	case error:
		color.Red(t.Error())
	default:
		color.Red("Неизвестный тип ошибки")
	}
}
```

Далее имплементируем эту функцию

`account/vault.go`
```Go
func NewVault(db Db) *VaultWithDb {
	// ..
	if err != nil {
		// color.Red("Не удалось разобрать файл data.json")
		
		output.PrintError("Не удалось разобрать файл data.json") // свежая ошибка
		
		// ..
	}
	// ..
}

func (vault *VaultWithDb) save() {
	vault.UpdatedAt = time.Now()
	data, err := vault.Vault.ToBytes()
	if err != nil {
		// color.Red("Не удалось перобразовать")
		output.PrintError(err) // теперь выводим свежую ошибку
	}
	vault.db.Write(data)
}
```

`files/files.go`
```Go
func (db *JsonDb) Write(content []byte) {
	file, err := os.Create(db.filename)
	if err != nil {
		// - fmt.Println(err)
		output.PrintError(err)
	}
	defer file.Close()
	_, err = file.Write(content)
	if err != nil {
		// - fmt.Println(err)
		output.PrintError(err)
		return
	}
	fmt.Println("Запись успешна")
}
```

`main.go`
```Go
func deleteAccount(vault *account.VaultWithDb) {
	url := promptData("Введите URL для поиска")
	isDeleted := vault.DeleteAccountByUrl(url)
	if isDeleted {
		color.Green("Удалено")
	} else {
		// - color.Red("Не найдено")
		output.PrintError("Не найдено")
	}
}

func createAccount(vault *account.VaultWithDb) {
	login := promptData("Введите логин")
	password := promptData("Введите пароль")
	url := promptData("Введите URL")
	myAccount, err := account.NewAccount(login, password, url)
	if err != nil {
		// - fmt.Println("Неверный формат URL или Логин")
		output.PrintError("Неверный формат URL или Логин")
		return
	}
	vault.AddAccount(*myAccount)
}
```

### Получение типа

Так же альтернативно мы можем проверять определённый тип значения с помощью конструкции `value.(<type>)`. Первым аргументом вернёт преобразованное из `any` значение в нужный тип данных, а вторым его статус (может ли оно быть переведено или нет в этот тип данных из `any`). 
Эта конструкция так же нужна именно для сужения типов и может подойти, когда у нас крайне ветвистая структура и много логики проверок 

`output / errors.go`
```Go
package output

import "github.com/fatih/color"

func PrintError(value any) {
	intValue, ok := value.(int)
	if ok {
		color.Red("Код ошибки: %d", intValue)
		return
	}
	
	strValue, ok := value.(string)
	if ok {
		color.Red(strValue)
		return
	}
	
	errorValue, ok := value.(error)
	if ok {
		color.Red(errorValue.Error())
		return
	}
	
	color.Red("Неизвестный тип ошибки")
}
```

Тут важно, что `value.(int)` проверяет тип. Если внутри `any` лежит `int64(10)`, то получим `0, false`. Отбросим `ok` и напишем `n := value.(int)` - получим панику. Для преобразования сначала достанем `int64` и только потом вызовем `int(n)`. В `type switch` для пустого интерфейсного значения можно добавить `case nil`.

А что, если мы хотим выводить закладку в своём формате? Вспомним наш тип `URL`. Для начала прямо в том же пакете добавим ему метод.

```go
func (u URL) String() string {
	return "Закладка " + string(u)
}
```

Теперь `fmt.Println(URL("https://go.dev"))` выведет `Закладка https://go.dev`. Мы только что реализовали интерфейс `fmt.Stringer`, у которого единственный метод `String() string`. В свой `type switch` мы так же можем добавить `case fmt.Stringer` и вызвать этот метод у любого подходящего типа.

### Generic

Очень часто такое бывает, что нам нужно передавать в качестве аргумента какую-то определённую группу аргументов, тип которых различается, но функционал - нет. Без такой возможности, мы будем писать одинаковые функции под каждый тип:

```Go
func sumInt(a, b int) int {
	return a + b
}

func sumFloat32(a, b float32) float32 {
	return a + b
}

func sumFloat64(a, b float64) float64 {
	return a + b
}
```

И вместо того, чтобы разделять функции по типам, мы можем задать центральный Generic, в рамках которого мы сможем выполнять операции доступные для переданного перечня типа данных

```Go
func sum[T int | float32 | float64 | int16 | int32 | string](a, b T) T {
	return a + b
}
```

Мы можем передать несколько параметров типа через запятую и определить для них разные ограничения. Какой конкретно тип можно будет передать, зависит от ограничения.

### Ограничения Generic

Мы не можем сужать типы по дженерикам. Единственный способ реализовать сужение - это насильно привести значение к `any`

```Go
func sum[T int | float32 | float64 | int16 | int32 | string](a, b T) T {
	switch t := a.(type) { // не можем
	}
	
	switch t := any(a).(type) { // можем
	case string:
		fmt.Println(t)
	}
}
```

Мы не можем вернуть какое-то одно цельное значение из union по дженерику. 
Если у нас в типах есть строка и число, то вернуть только строку мы не можем. Мы можем вернуть только результат операции переменных.

```Go
func sum[T int | float32 | float64 | int16 | int32 | string](a, b T) T {
	return "" // не можем
	return 1 // не можем
}

func sum[T int | float32 | float64 | int16 | int32](a, b T) T {
	return 1 // можем
}
```

Интерфейс с методами нельзя сделать одним из нескольких вариантов в таком union

```Go
func sum[T int | float32 | float64 | error | DB](a, b T) T { // ошибка
	return 1
}
```

Метод структуры может использовать параметры типа самой структуры. Объявить ещё один параметр типа прямо у метода не получится.

```Go
// эта запись будет невалидной, так как дженерик в методах невозможен
func (vault *VaultWithDb) FindAccountsByUrl[V any](url string) []Account {
```

Однако мы Можем использовать в качестве дженерика структуру 

```Go
package output

import (
	"github.com/ZeiZel/gomple/account"
	"github.com/fatih/color"
)

func sum[T account.Account](a T) T {  
    return a  
}
```

#### Что означает тильда в Generic

Вернёмся к приложению с транзакциями. Чтобы случайно не складывать количество операций с деньгами, мы завели отдельный тип для суммы в копейках.

```go
type Amount int64

func total[T int | int64](a, b T) T {
	return a + b
}
```

Вызовем `total(Amount(100), Amount(-20))`. Компилятор даже подскажет, чего нам не хватает.

```text
Amount does not satisfy int | int64 (possibly missing ~ for int64 in int | int64)
```

Сейчас мы перечислили два конкретных типа. А нам подойдёт любой, у которого в основе лежит один из них. Вынесем это ограничение отдельно и заодно посчитаем сразу весь слайс.

```go
type Money interface {
	~int | ~int64
}

func total[T Money](values ...T) T {
	var result T
	for _, value := range values {
		result += value
	}
	return result
}
```

```go
payments := []Amount{100, -20}
balance := total(payments...)
fmt.Printf("%T %d\n", balance, balance) // main.Amount 80
fmt.Println(total[Amount]())            // 0
```

В первом случае тип вывелся из аргументов. Во втором аргументов мы не передали, поэтому пришлось указать его явно. `Money` здесь можно использовать как ограничение. Объявить переменную `var amount Money` нельзя, так как мы задали в интерфейсе набор типов.

### Generic Structs

Мы можем использовать дженерики в структурах, чтобы передавать динамические значения

```Go
type List[T any] struct {
	elements []T
}

func (l *List[T]) addElement() {
}
```

#### Несколько параметров типа

А если хотим по ключу достать закладку из `map[string]string` и точно так же аккаунт из `map[int]Account`? С типом значения всё просто, мы с ним ничего не делаем. Напишем `any`. Попробуем то же самое для ключа и получим `invalid map key type K (missing comparable constraint)`.

```go
func lookup[K comparable, V any](items map[K]V, key K) (V, bool) {
	value, ok := items[key]
	return value, ok
}
```

`comparable` здесь даёт возможность сравнить два ключа. А если мы захотим вернуть копию нашей именованной map и сохранить её тип вместе с методами, добавим ещё один параметр.

```go
func clone[M ~map[K]V, K comparable, V any](items M) M {
	res := make(M, len(items))
	for k, v := range items {
		res[k] = v
	}
	return res
}
```

Аналогично для слайса запишем `S ~[]E, E any`. Если нам нужно только пройтись по элементам, хватит и обычного `[]E`.

Начиная с Go 1.24 даже наш [[#Type alias|псевдоним]] можно сделать обобщённым. Допустим, хотим один раз выводить каждый найденный домен.

```go
type Set[T comparable] = map[T]struct{}
```

```go
seen := Set[string]{}
for _, host := range []string{"go.dev", "go.dev", "example.com"} {
	if _, ok := seen[host]; ok {
		continue
	}
	seen[host] = struct{}{}
	fmt.Println(host)
}
```

Нас интересует только наличие ключа, поэтому в качестве значения положили пустую структуру. Для типа `Set[string]` мы явно указали, что ключом будет строка.

#### Generic ввода

Функция `promptData` принимает в качестве аргумента слайс строк и выводит их друг под другом последовательно. Справа от последнего переданного элемента, мы должны вывести `:`

`main.go`
```Go
func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault(files.NewJsonDb("data.json"))
	// vault := account.NewVault(cloud.NewCloudDb("https://a.ru"))
Menu:
	for {
		// передаём сюда слайс со всеми опциями
		variant := promptData([]string{
			"1. Создать аккаунт",
			"2. Найти аккаунт",
			"3. Удалить аккаунт",
			"4. Выход",
			"Выберите вариант",
		})
		
		switch variant {
		case "1":
			createAccount(vault)
		case "2":
			findAccount(vault)
		case "3":
			deleteAccount(vault)
		default:
			break Menu
		}
	}

}

func findAccount(vault *account.VaultWithDb) {
	url := promptData([]string{"Введите URL для поиска"})
	accounts := vault.FindAccountsByUrl(url)
	if len(accounts) == 0 {
		color.Red("Аккаунтов не найдено")
	}
	for _, account := range accounts {
		account.Output()
	}
}

func deleteAccount(vault *account.VaultWithDb) {
	url := promptData([]string{"Введите URL для поиска"})
	isDeleted := vault.DeleteAccountByUrl(url)
	if isDeleted {
		color.Green("Удалено")
	} else {
		output.PrintError("Не найдено")
	}
}

func createAccount(vault *account.VaultWithDb) {
	// передаём сюда слайс от строки
	login := promptData([]string{"Введите логин"})
	password := promptData([]string{"Введите пароль"})
	url := promptData([]string{"Введите URL"})
	
	myAccount, err := account.NewAccount(login, password, url)
	if err != nil {
		output.PrintError("Неверный формат URL или Логин")
		return
	}
	vault.AddAccount(*myAccount)
}

// принимает дженерик от слайса
func promptData[T any](prompt []T) string {
	for i, line := range prompt {
		if i == len(prompt)-1 {
			fmt.Printf("%v: ", line)
		} else {
			fmt.Println(line)
		}
	}
	var res string
	fmt.Scanln(&res)
	return res
}
```



## Продвинутые функции

### Тип функции

Запись типа функции выглядит почти так же, как это выглядело бы в интефрейсе

```Go
var menu = map[string]func(string, int)(int, error){}
```

И далее реализуем выбор списка меню не через switch, а через получение функции из мапы

`main.go`
```go
// методы списка меню
var menu = map[string]func(*account.VaultWithDb){
	"1": createAccount,
	"2": findAccount,
	"3": deleteAccount,
}

func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault(files.NewJsonDb("data.json"))
	// vault := account.NewVault(cloud.NewCloudDb("https://a.ru"))
Menu:
	for {
		variant := promptData([]string{
			"1. Создать аккаунт",
			"2. Найти аккаунт",
			"3. Удалить аккаунт",
			"4. Выход",
			"Выберите вариант",
		})
		
		// получаем функцию из списка
		menuFunc := menu[variant]
		
		// проверяем существование
		if menuFunc == nil {
			break Menu
		}
		
		// вызываем
		menuFunc(vault)
	}

}
```

Теперь видно, зачем мы делали проверку на `nil`. Для несуществующего ключа map вернёт нулевое значение функции. Если сразу выполнить `menu[variant](vault)`, приложение упадёт. Длинную сигнатуру можно вынести в `type Action func(*account.VaultWithDb)` и записать меню как `map[string]Action`.

### Передача функции

Так же мы можем передавать функции, как аргумент, в другую функцию

Например, нам нужно универсонализировать функцию `FindAccountsByUrl`, которую мы переименуем в `FindAccounts`. Вместо поиска по URL, она будет передавать в `checker` полностью всю сущность `Account` и строку для поиска, а возвращать по интерфейсу `bool` с результатом поиска. 

`account / vault.go`
```Go
func (vault *VaultWithDb) FindAccounts(
	str string, 
	checker func(Account, string) bool
) []Account {
	var accounts []Account
	
	for _, account := range vault.Accounts {
		isMatched := checker(account, str)
		if isMatched {
			accounts = append(accounts, account)
		}
	}
	
	return accounts
}
```

Далее в `findAccount` мы вызываем `FindAccounts`, в который передаём искомый url и саму функцию `checkUrl`, по которой будет происходить поиск. Искать мы будем так же по url. 
Но теперь у нас есть возможность создавать вне основной функции сколько угодно функций для поиска по разным параметрам нашей сущности. 

`main.go`
```Go
func checkUrl(acc account.Account, str string) bool {
	return strings.Contains(acc.Url, str)
}

func findAccount(vault *account.VaultWithDb) {
	url := promptData([]string{"Введите URL для поиска"})
	
	accounts := vault.FindAccounts(url, checkUrl)
	
	if len(accounts) == 0 {
		color.Red("Аккаунтов не найдено")
	}
	for _, account := range accounts {
		account.Output()
	}
}
```

### Анонимные функции

Так же для экономии места мы можем передать анонимную функцию с той же самой сигнатурой, только без имени. Таким образом мы сразу создадим и передадим функцию в качестве аргумента

`main.go`
```Go
func findAccount(vault *account.VaultWithDb) {
	url := promptData([]string{"Введите URL для поиска"})
	// - accounts := vault.FindAccounts(url, checkUrl)
	accounts := vault.FindAccounts(
		url, 
		func(acc account.Account, str string) bool {
			return strings.Contains(acc.Url, str)
		}
	)
	
	if len(accounts) == 0 {
		color.Red("Аккаунтов не найдено")
	}
	
	for _, account := range accounts {
		account.Output()
	}
}

// эту функцию удаляем
// func checkUrl(acc account.Account, str string) bool {
// 	return strings.Contains(acc.Url, str)
// }
```

#### Поиск по логину

Нужно реализовать отдельный метод поиска аккаунта по логину

`main.go`
```Go
package main

import (
	"demo/password/account"
	"demo/password/files"
	"demo/password/output"
	"fmt"
	"strings"

	"github.com/fatih/color"
)

var menu = map[string]func(*account.VaultWithDb){
	"1": createAccount,
	"2": findAccountByUrl,
	"3": findAccountByLogin,
	"4": deleteAccount,
}

func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault(files.NewJsonDb("data.json"))
	// vault := account.NewVault(cloud.NewCloudDb("https://a.ru"))
Menu:
	for {
		variant := promptData([]string{
			"1. Создать аккаунт",
			"2. Найти аккаунт по URL",
			"3. Найти аккаунт по логину",
			"4. Удалить аккаунт",
			"5. Выход",
			"Выберите вариант",
		})
		menuFunc := menu[variant]
		if menuFunc == nil {
			break Menu
		}
		menuFunc(vault)
	}

}

func findAccountByUrl(vault *account.VaultWithDb) {
	url := promptData([]string{"Введите URL для поиска"})
	accounts := vault.FindAccounts(url, func(acc account.Account, str string) bool {
		return strings.Contains(acc.Url, str)
	})
	outputResult(&accounts)
}

func findAccountByLogin(vault *account.VaultWithDb) {
	login := promptData([]string{"Введите логин для поиска"})
	accounts := vault.FindAccounts(login, func(acc account.Account, str string) bool {
		return strings.Contains(acc.Login, str)
	})
	outputResult(&accounts)
}

// переиспользуемый метод для вывода аккаунтов
func outputResult(accounts *[]account.Account) {
	if len(*accounts) == 0 {
		color.Red("Аккаунтов не найдено")
	}
	
	for _, account := range *accounts {
		account.Output()
	}
}
```

### Динамическое число аргументов

Динамическое число аргументов описывается через `...<тип>`, что говорит нам о том, что функция получит все аргументы, которые мы передадим просто через запятую, в виде слайса. 

То есть заменив передачу аргументов в `promptData` из `[]string` на `...string`, мы избавляем себя от необходимости передавать аргументы в виде массива. Сама функция в итоге не изменит своей логики, так как все промпты в неё попадут в виде слайса. 

Объявлять такую запись можно только в конце после всех аргументов функции, а до неё число аргументов не ограничено. 

Так же мы можем деструктуризировать уже имеющийся массив в список аргументов через запятую, если добавим оператор деструктуризации `<массив>...`

`main.go`
```Go
var menu = map[string]func(*account.VaultWithDb){
	"1": createAccount,
	"2": findAccountByUrl,
	"3": findAccountByLogin,
	"4": deleteAccount,
}

// выносим массив вариантом
var menuVariants = []string{
	"1. Создать аккаунт",
	"2. Найти аккаунт по URL",
	"3. Найти аккаунт по логину",
	"4. Удалить аккаунт",
	"5. Выход",
	"Выберите вариант",
}

func main() {
	fmt.Println("__Менеджер паролей__")
	vault := account.NewVault(files.NewJsonDb("data.json"))
Menu:
	for {
		// деструктуризируем и вкладываем сюда массив вариантов
		variant := promptData(menuVariants...)
		menuFunc := menu[variant]
		if menuFunc == nil {
			break Menu
		}
		menuFunc(vault)
	}

}

func findAccountByUrl(vault *account.VaultWithDb) {
	// оставляем здесь строку
	url := promptData("Введите URL для поиска")
	// ...
}

func findAccountByLogin(vault *account.VaultWithDb) {
	// оставляем здесь строку
	login := promptData("Введите логин для поиска")
	// ...
}

func deleteAccount(vault *account.VaultWithDb) {
	// оставляем здесь строку
	url := promptData("Введите URL для поиска")
	// ...
}

func createAccount(vault *account.VaultWithDb) {
	// оставляем здесь строку
	login := promptData("Введите логин")
	password := promptData("Введите пароль")
	url := promptData("Введите URL")
	// ...
}

// и сюда мы передаём деструктуризированный массив строк
func promptData(prompts ...string) string {  
    for i, line := range prompts {  
       if i == len(prompts)-1 {  
          fmt.Printf("%v: ", line)  
       } else {  
          fmt.Println(line)  
       }  
    }  
    var res string  
    fmt.Scan(&res)  
    return res  
}
```

### Замыкание

Замыкание - это механизм языка, который подразумевает сохранение и использование контекста вызова и создания функции. 

В данном примере мы создали из родительской функции - дочернюю. Дочерняя функция сохраняет контекст родительской, если первая использует данные из второй. 

`main.go`
```Go
func menuCounter(label string) func(int) {  
    i := 0  
    return func(outer int) {  
       i++  
       fmt.Printf("[%s] - [%d] - Количество вызовов: %d", label, outer, i)  
    }  
}  
  
func main() {  
    fmt.Println("__Менеджер паролей__")  
    vault := account.NewVault(files.NewJsonDb("data.json"))  
  
    counter := menuCounter("first")  
    counter2 := menuCounter("second")  
  
Menu:  
    for {  
       counter(1)  
       counter2(2)  
       variant := promptData(menuVariants...)
```



### Рекурсия

Вернёмся к нашим закладкам. Допустим, внутри папки «Разработка» лежит папка «Go», а в ней - «Документация». Как теперь посчитать общее количество ссылок?

Можно написать три вложенных цикла. А если завтра мы создадим четвёртую папку?

Первое, что хочется сделать - положить папку в папку.

```go
type Folder struct {
	Child Folder // invalid recursive type: Folder refers to itself
}
```

Сколько памяти нужно выделить под одну такую структуру? Чтобы посчитать её размер, нам сначала нужно знать размер такой же структуры внутри. Для одного потомка можно было бы положить указатель `*Folder`. Но у нас их может быть несколько, поэтому возьмём слайс. Размер самого описания слайса известен заранее.

`main.go`
```go
package main

import "fmt"

type Folder struct {
	Name     string
	Links    []string
	Children []Folder
}

func countLinks(folder Folder) int {
	count := len(folder.Links)
	for _, child := range folder.Children {
		count += countLinks(child)
	}
	return count
}

func main() {
	docs := Folder{Name: "Документация", Links: []string{"go.dev/doc", "pkg.go.dev"}}
	goFolder := Folder{Name: "Go", Links: []string{"go.dev"}, Children: []Folder{docs}}
	dev := Folder{Name: "Разработка", Children: []Folder{goFolder}}
	fmt.Println(countLinks(dev)) // 3
}
```

Рекурсия - это когда функция вызывает сама себя, в том числе через другие функции. Пойдём по стеку в обратную сторону.

1. В «Документации» лежат две ссылки. Дочерних папок нет, в цикл мы не заходим, возвращаем 2. Это и есть условие выхода.
2. У «Go» была одна своя ссылка. Добавляем к ней результат вызова для «Документации» и возвращаем 3.
3. У «Разработки» своих ссылок нет. Возвращаем `0 + 3`.

На каждом шаге мы переходили на уровень ниже. Если вместо `child` передадим `folder`, то будем снова и снова обходить одну папку. Стек горутины умеет расти, но и он закончится. Для обычного линейного списка закладок оставим `for`.

### Recover

А что, если при импорте закладок сторонний обработчик на одной папке вызывает `panic`? Хотим узнать, на какой именно, и иметь возможность обработать следующую.

```go
func importFolder(folder Folder, load func(Folder)) (err error) {
	defer func() {
		if reason := recover(); reason != nil {
			err = fmt.Errorf("импорт папки %q: %v", folder.Name, reason)
		}
	}()
	load(folder)
	fmt.Println("Папка импортирована")
	return nil
}
```

```go
err := importFolder(dev, func(Folder) { panic("нет обработчика") })
fmt.Println(err) // импорт папки "Разработка": нет обработчика
fmt.Println("Вернулись в main")
```

Строки «Папка импортирована» мы не увидим. При панике идём обратно по стеку, выполняя `defer`. Внутри отложенной функции напрямую вызвали `recover()`, получили значение из `panic` и записали ошибку в именованный результат. `importFolder` завершилась, а мы продолжили работу в `main`.

Вне паники `recover()` вернёт `nil`. Перехватить так панику из другой горутины тоже нельзя. В реальном импорте ещё важно понимать, какие изменения успел сделать обработчик до падения. `recover` их не откатит. Ошибки разбора нашего собственного файла по-прежнему возвращаем через `error`.

## Env и шифрование

### Получение env

С помощью `Getenv` мы получаем определённую переменную.
С помощью `Environ` мы получаем все переменные, которые нам доступны, в окружении. 

`main.go`
```go
func main() {
	fmt.Println("__Менеджер паролей__")
	res := os.Getenv("VAR")
	fmt.Println(res)

	for _, e := range os.Environ() {
		// разбиваем строку на 2 по разделителю =
		pair := strings.SplitN(e, "=", 2)
		fmt.Println(pair[0])
	}
}
```

### Чтение env

Env файлы - это основной формат хранения секретов во время локальной разработки. Этот стандарт применяется при разработке любого приложения на любом языке. 

`.env`
```
KEY=23523242574376835675
```

Он всегда должен добавляться в `.gitignore`. 

`.gitignore`
```
data.json
/.env*
```

Для автоматизации чтения переменных окружения для приложения из `.env` во время разработки, стоит установить библиотеку `godotenv`

```bash
go get github.com/joho/godotenv
```

Применяется она крайне просто: нам достаточно вызвать `godotenv.Load` и все переменные из `.env` будут доступны в окружении приложения. 

`maing.go`
```go

func main() {
	fmt.Println("__Менеджер паролей__")
	
	// загружаем переменную в окружение
	err := godotenv.Load()
	
	// обрабатываем отсутстве хоть какого-либо .env.*
	if err != nil {
		output.PrintError("Не удалось найти env файл")
	}
	
	// получаем переменную из .env
	res := os.Getenv("VAR")
	fmt.Println(res)

	for _, e := range os.Environ() {
		pair := strings.SplitN(e, "=", 2)
		fmt.Println(pair[0])
	}
}
```

И теперь сохраним зависимость `godotenv` в приложении, как прямую

```bash
go mod tidy
```

### Encrypter struct

Создаём отдельный пакет, который будет заниматься шифрованием и дешифрованием данных на основе ключа из переменной окружения. 

`encrypter / encrypter.go`
```Go
package encrypter

import "os"

type Encrypter struct {
	Key string
}

func NewEncrypter() *Encrypter {
	// получаем ключ
	key := os.Getenv("KEY")
	
	// если его нет, то паникуем
	if key == "" {
		panic("Не передан параметр KEY в переменные окружения")
	}
	
	return &Encrypter{
		Key: key,
	}
}

func (enc *Encrypter) Encrypt(plainStr []byte) []byte {
	return ""
}

func (enc *Encrypter) Decrypt(encryptedStr []byte) []byte {
	return ""
}
```

Далее добавляем в структуру зависимость от энкриптера

`account / vault.go`
```Go
package account

import (
	"demo/password/encrypter"
	"demo/password/output"
	"encoding/json"
	"strings"
	"time"
)

type VaultWithDb struct {
	Vault
	db  Db
	// добавляем внедрение энкриптера
	enc encrypter.Encrypter
}

// внедряем encrypter в структуру
func NewVault(db Db, enc encrypter.Encrypter) *VaultWithDb {
	file, err := db.Read()
	
	if err != nil {
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db:  db,
			enc: enc,
		}
	}
	
	var vault Vault
	err = json.Unmarshal(file, &vault)
	
	if err != nil {
		output.PrintError("Не удалось разобрать файл data.json")
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db:  db,
			enc: enc,
		}
	}
	
	return &VaultWithDb{
		Vault: vault,
		db:    db,
		enc:   enc,
	}
}
```

Далее в основной функции просто инжектируем энкриптер

`main.go`
```Go
func main() {
	fmt.Println("__Менеджер паролей__")
	
	// загружаем окружение
	err := godotenv.Load()
	
	if err != nil {
		output.PrintError("Не удалось найти env файл")
	}
	
	vault := account.NewVault(
		files.NewJsonDb("data.json"), 
		// внедряем созданный энкриптер
		*encrypter.NewEncrypter()
	)

Menu:
	for {
		variant := promptData(menuVariants...)
		menuFunc := menu[variant]
		if menuFunc == nil {
			break Menu
		}
		menuFunc(vault)
	}

}
```

### Шифрование данных

Далее реализуем метод для шифрования данных: 

1. Сначала мы создаём блочный шифр AES из нашего key
	1. AES - блочный шифр, работает с блоками по 128 бит.
	2. Наш секретный ключ `Key` должен быть 16, 24 или 32 байта → AES-128/192/256
2. Далее мы должны обернуть AES в режим GCM
	1. GCM (Galois/Counter Mode) — режим работы блочного шифра. Переход в этот режим два свойства одновременно:
		1. Шифрование (конфиденциальность)
		2. Аутентификацию (целостность + защита от подмены данных)
	2. Все вышеописанные свойства называются AEAD - Authenticated Encryption with Associated Data.
3. Генерируем Nonce
	1. Nonce (Number used ONCE) — одноразовое случайное число, 12 байт для GCM.
	2. Это даёт нам возможность гарантировать, что одни и те же данные, зашифрованные одним ключом, каждый раз дают РАЗНЫЙ шифротекст
4. Шифруем через Seal
	1. Seal(dst, nonce, plaintext, additionalData) → зашифрованные байты + тег аутентификации.
		1. Первый аргумент dst=nonce означает: PREPEND nonce прямо перед шифротекстом.
		2. Итоговый результат: `[ nonce (12 байт) | ciphertext | auth tag (16 байт) ]`

>[!warning] Повторное использование nonce с тем же ключом — критическая уязвимость!

`encrypter/encrypter.go`
```Go
package encrypter

import (
    "crypto/aes"    // AES — симметричный блочный шифр 
    "crypto/cipher" // Интерфейсы для режимов блочного шифрования
    "crypto/rand"   // Криптографически безопасный генератор случайных чисел
    "io"            // Для io.ReadFull — гарантирует полное чтение буфера
    "os"
)

func (enc *Encrypter) Encrypt(plainStr []byte) []byte {
    // 1
    block, err := aes.NewCipher([]byte(enc.Key))
    if err != nil {
        panic(err.Error())
    }

    // 2
    aesGCM, err := cipher.NewGCM(block)
    if err != nil {
        panic(err.Error())
    }

    // 3
    nonce := make([]byte, aesGCM.NonceSize()) // обычно 12 байт
    _, err = io.ReadFull(rand.Reader, nonce)  // заполняем случайными байтами из ОС
    if err != nil {
        panic(err.Error())
    }

    // 4
    // При расшифровке: сначала читаем первые 12 байт как nonce, остальное — данные.
    return aesGCM.Seal(nonce, nonce, plainStr, nil)
}
```

| Термин       | Расшифровка                                   | Суть                                                 |
| ------------ | --------------------------------------------- | ---------------------------------------------------- |
| **AES**      | Advanced Encryption Standard                  | Симметричный блочный шифр (стандарт шифрования NIST) |
| **GCM**      | Galois/Counter Mode                           | Режим шифрования + аутентификации                    |
| **Nonce**    | Number used ONCE                              | Одноразовое случайное число (12 байт)                |
| **AEAD**     | Authenticated Encryption with Associated Data | Гарантирует и конфиденциальность, и целостность      |
| **Auth tag** | Authentication tag                            | 16-байтная «подпись» шифротекста                     |
| **Seal**     | —                                             | Зашифровать и приклеить auth tag                     |

### Расшифровка данных

Расшифровка текста всю первую половину операций будет выглядеть точно так же, как и шифрование. Во всём остальном всё куда проще: 

1. Достаём длину nonce
2. Далее разбиваем зашифрованный текст на две части, где первой будет nonce, а второй  зашифрованный текст
3. Далее, через GCM с помощью nonce расшифровываем текст

`encrypter / encrypter.go`
```Go
func (enc *Encrypter) Decrypt(encryptedStr []byte) []byte {
	block, err := aes.NewCipher([]byte(enc.Key))
	
	if err != nil {
		panic(err.Error())
	}
	
	aesGCM, err := cipher.NewGCM(block)
	
	if err != nil {
		panic(err.Error())
	}
	
	// 1
	nonceSize := aesGCM.NonceSize()
	// 2
	nonce, cipherText := encryptedStr[:nonceSize], encryptedStr[nonceSize:]
	// 3
	plainText, err := aesGCM.Open(nil, nonce, cipherText, nil)
	
	if err != nil {
		panic(err.Error())
	}
	
	return plainText
}
```

#### Применение шифрования

Сначала нам нужно сгенерировать правильный ключ по стандартам AES на любом из доступных ресурсов

```bash
KEY=2a042ae034904841deda1723bd014546
```

Далее мы будем сохранять наши данные уже не в `.json`, а в `.vault`, так как теперь у нас будет хранится в зашифрованном формате

`.gitignore`
```
/.env*
/*.vault
```

Далее нам остаётся только интегрировать шифрование в `save` и дешифрование при создании `Vault` в конструкторе

`account / vault.go`
```Go
func NewVault(db Db, enc encrypter.Encrypter) *VaultWithDb {
	file, err := db.Read()
	if err != nil {
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db:  db,
			enc: enc,
		}
	}
	
	// для получения данных сразу их декриптим
	data := enc.Decrypt(file)
	var vault Vault
	
	// достаём JSON из data
	err = json.Unmarshal(data, &vault)
	// логируем найденные
	color.Cyan("Найдено %d аккаунтов", len(vault.Accounts))
	
	if err != nil {
		output.PrintError("Не удалось разобрать файл data.vault")
		return &VaultWithDb{
			Vault: Vault{
				Accounts:  []Account{},
				UpdatedAt: time.Now(),
			},
			db:  db,
			enc: enc,
		}
	}
	return &VaultWithDb{
		Vault: vault,
		db:    db,
		enc:   enc,
	}
}

func (vault *VaultWithDb) save() {
	vault.UpdatedAt = time.Now()
	data, err := vault.Vault.ToBytes()
	
	// шифруем байты
	encData := vault.enc.Encrypt(data)
	if err != nil {
		output.PrintError(err)
	}
	
	// сохраняем шифрованные данные в байтах
	vault.db.Write(encData)
}
```

Далее переименовываем файл, в который мы будем записывать данные

`main.go`
```Go
func main() {
	// ..
	
	// пакуем все данные в файл data.vault
	vault := account.NewVault(files.NewJsonDb("data.vault"), *encrypter.NewEncrypter())
	
	// ...
}

```

Теперь у нас работает и запись, и чтение шифрованных данных

```bash
> go run .

Выберите вариант: 1
Введите URL: https://ya.ru          
Введите логин: olegooloft
Введите пароль: asdfqw32wwwwwc3a3
Файл успешно записан

Выберите вариант: 2
Введите URL для поиска: ya
olegooloft
asdfqw32wwwwwc3a3
https://ya.ru
```



## HTTP запросы

### Создание нового проекта

`go.mod`
```Go
module ZeiZel/weather

go 1.26
```

`main.go`
```Go
package main

import "fmt"

func main() {
	fmt.Println("Новый проект")
}
```

### План проекта

Мы реализуем CLI утилиту со следующим flow:

1. С помощью команды `weather` пользователь будет запускать утилиту у себя на ПК
2. Если вызов будет происходить без параметров, то мы выводим погоду в городе по текущему IP. Получаем IP по месту мы через API `https://ipapi.co/json`
3. Если вызов происходит с флагами `city` или `format`, то они передаются в запрос на сервис погоды. Получаем погоду через сервис `https://wttr.in/moscow?format=1`, в который просто передаём дату и формат
 
![](../../_png/Pasted%20image%2020260501111529.png)

### CLI флаги

В Go есть достаточно мощный встроенный пакет `flag`, который позволяет работать с переданными аргументами в утилиту через флаги. 

- `flag.String|Int|Bool|Duration|...` - позволяют нам вытащить данные по определённому типу. В них мы сначала передаём имя, потом дефолтное значение, затем описание флага. Возвращает он указатель. 
- `flag.Parse` - метод, который мы обязательно вызываем только После вызова всех флагов в коде. Если какой-то флаг будет объявлен после вызова `Parse`, то его указатель будет ссылаться только на дефолтное значение.

`maing.go`
```Go
import (
	"flag"
	"fmt"
)

func main() {
	// объявляем флаги
	city := flag.String("city", "", "Город пользователя")
	format := flag.Int("format", 1, "Формат вывода погоды")

	// парсим флаги
	flag.Parse()

	// выводим данные, переданные во флаги
	fmt.Println(*city)
	fmt.Println(*format)
}
```

```bash
> go run .

1

> go run . --city=moscow --format=2
moscow
2
```

### Readers

`io.Reader` - интерфейс, через который мы можем читать данные из потока.

`main.go`
```Go
package main

import (
	"flag"
	"fmt"
	"io"
	"strings"
)

func main() {
	fmt.Println("Новый проект")
	city := flag.String("city", "", "Город пользователя")
	format := flag.Int("format", 1, "Формат вывода погоды")

	flag.Parse()

	fmt.Println(*city)
	fmt.Println(*format)

	// создаём новый поток данных
	r := strings.NewReader("Привет! Я поток данных")
	// определяем размер блока, с которым мы будем работать
	block := make([]byte, 4)
	for {
		// читаем блок
		_, err := r.Read(block)
		// выводим его
		fmt.Printf("%q\n", block)
		// если файл закончился, то выходим из цикла
		if err == io.EOF {
			break
		}
	}
}
```

В начале строки на русскую букву в UTF-8 приходится по два байта. Но у пробела и `!` всего по одному. Поэтому дальше граница блока в 4 байта попадает прямо в середину буквы.

```bash
> go run . 

"Пр"
"ив"
"ет"
"! Я"
" п\xd0"
"\xbeт\xd0"
"\xbeк "
"да"
"нн"
"ых"
"ых"
```

#### Почему два раза вывелось «ых»

Давайте посмотрим на первый результат `Read`, который мы выкинули через `_`. Это количество байтов, которые мы **в этот раз** записали в `block`. Когда дошли до конца строки, получили `0, io.EOF`. А в самом `block` остались байты от прошлого чтения. Мы их ещё раз и вывели.

Поменяем цикл в прошлом примере.

```go
for {
	n, err := r.Read(block)
	if n > 0 {
		fmt.Printf("%q\n", block[:n])
	}
	if err == io.EOF {
		break
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		return
	}
}
```

Почему сначала выводим и только потом проверяем ошибку? `io.Reader` имеет право одним вызовом отдать и последние байты, и `io.EOF`. Если на этом месте сделать `break`, мы их потеряем. А `0, nil` само по себе ещё не означает конец потока.

```go
type Reader interface {
	Read(p []byte) (n int, err error)
}

type Writer interface {
	Write(p []byte) (n int, err error)
}
```

Со стороны записи, если приняли меньше `len(p)` байтов, то обязаны вернуть и ошибку. Для неполной записи есть `io.ErrShortWrite`. Обрати внимание на сигнатуры. Наши `ByteReader` и `ByteWriter` из менеджера паролей под эти интерфейсы не подходят.

### Потоки ввода и вывода

Допустим, прогноз погоды мы хотим и вывести в консоль, и сохранить в файл. Зачем нам вообще проходиться по блокам вручную, если мы их никак не меняем?

```go
func output(src io.Reader, file io.Writer) error {
	dst := io.MultiWriter(os.Stdout, file)
	n, err := io.Copy(dst, src)
	if err != nil {
		return err
	}
	_, err = fmt.Fprintf(os.Stderr, "Скопировали %d байт\n", n)
	return err
}
```

Первым аргументом в `io.Copy` передаём **куда**, вторым - **откуда**. В качестве `src` можно передать `strings.NewReader("Москва +14\n")`, файл или прямо `os.Stdin`. `MultiWriter` последовательно передаст очередную порцию каждому получателю. При штатном окончании ввода `Copy` вернёт `nil`. Закрытием файла по-прежнему занимается тот, кто его открыл.

Если хотим проверить вывод без файла, можно передать в `output` указатель на `bytes.Buffer`. В конце через `buf.String()` получим всё, что записали в буфер.

`fmt.Print` пишет в `os.Stdout`. В `fmt.Fprint`, `Fprintln` и `Fprintf` мы сами передаём, куда писать. Для готовой строки есть ещё `io.WriteString(dst, text)`. Все они вернут количество записанных байтов и ошибку. Зачем для диагностики мы указали `os.Stderr`, увидим при перенаправлении вывода.

### Ввод нескольких городов

А что, если нам нужно получить прогноз не только для Москвы, но ещё и для Нижнего Новгорода? Попробуем для начала считать номер формата и название города.

```go
r := strings.NewReader("2 Нижний Новгород\n")
var format int
var city string
n, err := fmt.Fscan(r, &format, &city)
fmt.Println(n, err, format, city) // 2 <nil> 2 Нижний
```

И даже ошибки нет. `Fscan` разбил ввод по пробельным символам и успешно заполнил обе переменные. `Fscanln` потребует после последнего аргумента конец строки или ввода. Через `fmt.Fscanf(r, "format=%d", &format)` можно задать формат явно. У `Scan`, `Scanln` и `Scanf` источник уже задан - `os.Stdin`.

Договоримся, что у нас один город на строку. Напишем пока только подготовку списка к запросам. Сразу сможем проверить её отдельно от API погоды.

`main.go`
```go
package main

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"strings"
)

func cities(src io.Reader, dst io.Writer) error {
	scanner := bufio.NewScanner(src)
	scanner.Buffer(make([]byte, 4096), 1024*1024)
	out := bufio.NewWriter(dst)
	for scanner.Scan() {
		city := strings.TrimSpace(scanner.Text())
		if city == "" {
			continue
		}
		if _, err := fmt.Fprintln(out, city); err != nil {
			return err
		}
	}
	if err := scanner.Err(); err != nil {
		return err
	}
	return out.Flush()
}

func main() {
	if err := cities(os.Stdin, os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
```

```bash
printf ' Москва \n\nНижний Новгород\n' | go run . > cities.txt
cat cities.txt
```

```text
Москва
Нижний Новгород
```

Сообщения об ошибках останутся в терминале. В `cities.txt` мы перенаправили только стандартный вывод.

Уберём `out.Flush()` и вернём просто `nil`. На этих двух строках файл окажется пустым. Мы записали их в буфер, но так и не передали дальше. `Flush` возвращает ошибку записи и сам файл не закрывает.

`Scanner` по умолчанию отдаёт строки. Через `scanner.Split(bufio.ScanWords)` мы бы опять разделили Нижний Новгород. `Scan() == false` может означать и конец файла, и ошибку, поэтому проверили `Err`. У сканера есть ограничение на размер одного элемента, по умолчанию около 64 КиБ. В примере подняли его до 1 МиБ до первого чтения. Если нам нужно самим решать, сколько читать за один раз, можно взять `bufio.Reader`. Он нам пригодится в [[#TCP сервер]].

### Первый HTTP запрос

Реализуем пакет `geo`, в котором мы сразу будем создавать структуру с локацией пользователя.

`geo / geo.go`
```Go
package geo

import (
	"encoding/json"
	"errors"
	"io"
	"net/http"
)

type GeoData struct {
	City string `json:"city"`
}

func GetMyLocation(city string) (*GeoData, error) {
	// если город есть, то создаём его
	if city != "" {
		return &GeoData{
			City: city,
		}, nil
	}

	// если города нет, то запрашиваем через GET данные по адресу
	resp, err := http.Get("https://ipapi.co/json/")
	if err != nil {
		return nil, err
	}
	
	// закрываем чтение Body, чтобы не утекала память
	defer resp.Body.Close()

	// проверяем, что статус должен быть 200
	if resp.StatusCode != http.StatusOK {
		return nil, errors.New("NOT200")
	}
	
	// читаем стримом полностью весь ответ от сервера
	body, err := io.ReadAll(resp.Body)
	
	if err != nil {
		return nil, err
	}
	
	var geo GeoData
	// потом записываем ответ напрямую в структуру
	json.Unmarshal(body, &geo)
	
	return &geo, nil
}
```

В конце остаётся только добавить запрос города в основную функцию

`main.go`
```Go
package main

import (
	"demo/weather/geo"
	"flag"
	"fmt"
)

func main() {
	fmt.Println("Новый проект")
	city := flag.String("city", "", "Город пользователя")

	flag.Parse()

	fmt.Println(*city)
	geoData, err := geo.GetMyLocation(*city)
	if err != nil {
		fmt.Println(err.Error())
	}
	fmt.Println(geoData)
}
```

### Query параметры

Далее нам нужно реализовать пакет для получения погоды по нашей дате, которую мы получаем из пакета `geo`. 

Для совершения данного запроса нам понадобится добавить в него параметр `format`, который мы могли бы передать в виде строки, но если параметров будет много, то работать с каждым в таком формате будет неудобно. 
Для решения этой проблемы существует `url.Values`, который позволяет собрать мапу `query` параметров и передать их в `baseUrl.RawQuery`

`weather/weather.go`
```Go
package weather

import (
	"demo/weather/geo"
	"fmt"
	"io"
	"net/http"
	"net/url"
)

func GetWeather(geo geo.GeoData, format int) string {
	baseUrl, err := url.Parse("https://wttr.in/" + geo.City)
	
	if err != nil {
		fmt.Println(err.Error())
		return ""
	}
	
	params := url.Values{}
	
	// просто преобразовать к строке - не будет работать
	// params.Add("format", string(format))	
	params.Add("format", fmt.Sprint(format))
	baseUrl.RawQuery = params.Encode()
	
	resp, err := http.Get(baseUrl.String())
	
	if err != nil {
		fmt.Println(err.Error())
		return ""
	}
	
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	
	if err != nil {
		fmt.Println(err.Error())
		return ""
	}
	
	return string(body)
}
```

Далее передаём полученную локацию в пакет погоды

`main.go`
```Go
package main

import (
	"ZeiZel/weather/geo"  
	"ZeiZel/weather/weather"
	"flag"
	"fmt"
)

func main() {
	fmt.Println("Новый проект")
	city := flag.String("city", "", "Город пользователя")
	format := flag.Int("format", 1, "Формат вывода погоды")

	flag.Parse()

	fmt.Println(*city)
	geoData, err := geo.GetMyLocation(*city)
	if err != nil {
		fmt.Println(err.Error())
	}
	
	// получаем погоду
	weatherData := weather.GetWeather(*geoData, *format)
	fmt.Println(weatherData)
}
```



```bash
> go run . --city="Moscow" --format=1

Moscow
⛅  +7°C
```

### Debug приложения

Если в процессе разработки у нас появятся ошибки, которые мы не можем сразу отловить, то в нашей IDE всегда будет находиться debugger, который позволит нам поставить точки останова

![](../../_png/Pasted%20image%2020260501130508.png)

Дебаггер позволяет нам пройтись внутри приложения:

- step in - перейдёт внутрь функции и будет проходить точки останова и шаги там
- step out - даст выполнить функцию полностью и выйдет наверх
- run program - запускает программу до следующей точки останова (не по шагам)

Обычно, у нас отображается текущий файл с процессом и значения переменных, которые хранятся в них на момент выполнения

![](../../_png/Pasted%20image%2020260501130915.png)

### Post запрос

Далее нам нужно реализовать функцию `checkCity`, которая будет проверять город на существование и выводить ошибку, если переданного города не существует

`geo/geo.go`
```Go
package geo

import (
	"bytes"
	"encoding/json"
	"errors"
	"io"
	"net/http"
)

type GeoData struct {
	City string `json:"city"`
}

type CityPopulationResponse struct {
	Error bool `json:"error"`
}

func GetMyLocation(city string) (*GeoData, error) {
	if city != "" {
		// проверяем существование города 
		isCity := checkCity(city)
		if !isCity {
			// выкидываем ошибку, если города не существует
			panic("Такого города нет")
		}
		
		return &GeoData{
			City: city,
		}, nil
	}
	
	// ...
}

// функция для проверки существования города
func checkCity(city string) bool {
	// собираем тело запроса 
	postBody, _ := json.Marshal(map[string]string{
		"city": city,
	})
	
	// запрашиваем данные через POST
	resp, err := http.Post(
		// адрес запроса
		"https://countriesnow.space/api/v0.1/countries/population/cities", 
		// передаём заголовок для отправки тела с типом JSON
		"application/json", 
		// отправляем запрос в виде байт
		bytes.NewBuffer(postBody),
	)
	
	if err != nil {
		return false
	}
	
	// закрываем работу с Body
	defer resp.Body.Close()
	
	// читаем ответ
	body, err := io.ReadAll(resp.Body)
	
	if err != nil {
		return false
	}
	
	var populationResponse CityPopulationResponse
	
	json.Unmarshal(body, &populationResponse)
	
	// выводим boolean true, если город существует
	return !populationResponse.Error
}
```



```bash
> go run . --city="MosS" --format=1
MosS
☀️   +14°C

> go run . --city="MosSsdffw323sdcsdv" --format=1

MosSsdffw323sdcsdv
location not found: upstream error: opencage: invalid response
```



### Свой http.Client

Отключили сервис погоды, а наше приложение всё ещё ждёт ответа. Где в `http.Get` указать, сколько мы готовы ждать? Под капотом `Get`, `Head`, `Post` и `PostForm` пользуются `http.DefaultClient`. Заведём свой клиент.

`weather / client.go`
```go
package weather

import (
	"context"
	"fmt"
	"io"
	"net/http"
	"time"
)

var client = &http.Client{Timeout: 5 * time.Second}

func request(ctx context.Context, address string) (string, error) {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, address, nil)
	if err != nil {
		return "", err
	}
	req.Header.Set("Accept", "text/plain")
	resp, err := client.Do(req)
	if err != nil {
		return "", err
	}
	defer resp.Body.Close()

	if resp.StatusCode != http.StatusOK {
		return "", fmt.Errorf("погода: HTTP %d", resp.StatusCode)
	}
	const limit = 64 * 1024
	body, err := io.ReadAll(io.LimitReader(resp.Body, limit+1))
	if err != nil {
		return "", err
	}
	if len(body) > limit {
		return "", fmt.Errorf("ответ больше %d байт", limit)
	}
	return string(body), nil
}
```

У нас `GetWeather` пока возвращает только строку. После заполнения `baseUrl.RawQuery` заменим оставшуюся часть функции.

```go
result, err := request(context.Background(), baseUrl.String())
if err != nil {
	fmt.Println(err)
	return ""
}
return result
```

В `weather.go` добавим импорт `context` и уберём ставшие ненужными `io` и `net/http`. Пока передаём пустой контекст. Дальше через [[#WithTimeout]] сможем для конкретного города дать запросу, например, всего секунду.

- `Timeout` клиента учитывает и установку соединения, и редиректы, и чтение тела.
- На HTTP 500 мы вполне можем получить `err == nil`. Запрос дошёл и сервер ответил. Поэтому проверяем отдельно статус. `defer` ставим до этой проверки, чтобы закрыть тело и при раннем возврате.
- Если прочитаем ровно `limit` байт, то как поймём, что ответ не обрезали? Поэтому разрешили прочитать на один байт больше. `io.ReadAll` без ограничения вычитал бы весь ответ в память.

Для повторного использования HTTP/1.1 соединения важно прочитать тело до конца и закрыть его. Если тело ошибки нам не нужно, можно перед возвратом сделать `_, _ = io.Copy(io.Discard, io.LimitReader(resp.Body, 4096))`. Так мы попробуем дочитать короткий ответ, но не будем скачивать мегабайты ради переиспользования соединения. Ошибку дочитывания здесь пропускаем, так как всё равно возвращаем ошибку статуса.

Клиентом могут одновременно пользоваться несколько горутин. Соединения переиспользуются через `Transport`, поэтому оставляем один клиент на все запросы. Если понадобится отдельно задать время ожидания заголовков, при инициализации можно склонировать стандартный транспорт через `http.DefaultTransport.(*http.Transport).Clone()`, задать `ResponseHeaderTimeout` и передать его в поле `Transport` клиента.

## Тесты

### Arrange act Assert

Есть несколько конвенций по написанию Unit-тестов в Go:

- Если наш файл для тестирования называется `geo.go`, то мы должны создать файл `geo_test.go`, который будет содержать тесты для конкретного файла
- В `geo_test.go` мы можем указать два разных пакета:
	- `package geo` - положить тест в тот же самый пакет, что и тестируемый файл. Таким образом мы будем проводить White Box тестирование, то есть будем иметь возможность тестировать не полный цикл, а ещё и приватные функции этого пакета (camelCase)
	- `package geo_test` - выделение тестов в отдельный пакет, что приведёт к Black Box тестированию - то есть тестирование только публичного функционала
- Каждая функция тестирования начинается на `Test` продолжается как название тестируемой функции `TestGetMyLocation` и может иметь постфикс `TestGetMyLocationPositive`/`TestGetMyLocationNegative`

Для упрощения структуры тестовой функции, её нужно делить на 3 блока: 

- Arrange - подготовка теста перед началом работы
- Act - действие функции
- Assert - сравнение результата

`geo / geo_test.go`
```Go
// package geo
package geo_test

import "testing"

func TestGetMyLocation(t *testing.T) {
	// Arange - подготовка, expected результат, данные для функции

	// Act - выполняем функцию

	// Assert - проверка результата с expected

}
```

### Первый тест

Сначала вместо паники будем выводить ошибку

`geo/geo.go`
```Go
func GetMyLocation(city string) (*GeoData, error) {
	if city != "" {
		isCity := checkCity(city)
		if !isCity {
			// - panic("Такого города нет")
			return nil, errors.New("NOCITY")
		}
		return &GeoData{
			City: city,
		}, nil
	}
```

Далее по заранее определённым группам опишем наш тест: 

- сначала данные, которые мы ожидаем получить
- потом действие функции
- в конце сверим результаты

`geo / geo_test.go`
```Go
package geo_test  
  
import (  
    "ZeiZel/weather/geo"  
    "testing"
)  
  
func TestGetLocation(t *testing.T) {  
    // Arrange - подготовка, expected результат, данные для функции  
    city := "Moscow"  
    expected := geo.Location{  
       City: city,  
    }  
  
    // Act - выполняем функцию  
    location, err := geo.GetLocation(city)  
  
    // Assert - проверка результата с expected  
    if err != nil {  
       t.Fatal(err)  
    }  
  
    if location.City != expected.City {  
       t.Errorf("Получен %s, а ожидалось %s", location.City, expected.City)  
    }  
}
```

Далее запускаем тесты

```bash
> go test ./geo/geo_test.go

ok      command-line-arguments  1.390s
```

### Debug теста

Если не получается понять, по какой причине падают тесты, нам нужно запустить его так же в режиме дебага, где получится отладить полностью все шаги

![](../../_png/Pasted%20image%2020260501152528.png)

### Негативный тест

Для негативного теста создадим публичные константы с ошибками сервисов, которыми воспользуемся в тесте

`geo / geo.go`
```Go
// публичные ошибки
var ErrorNoCity = errors.New("NOCITY")  
var ErrorNot200 = errors.New("NOT200")  
  
func GetLocation(city string) (*Location, error) {  
    if city != "" {  
       isCity := checkCity(city)  
       if !isCity {  
		  // ошибка - нет города
          return nil, ErrorNoCity  
       }  
       return &Location{  
          City: city,  
       }, nil  
    }  
  
    resp, err := http.Get("https://ipapi.co/json/")  
  
    if err != nil {  
       return nil, err  
    }  
  
    defer resp.Body.Close()
    if resp.StatusCode != http.StatusOK {  
	   // ошибка - ответ не 200
       return nil, ErrorNot200  
    }  
  
    body, err := io.ReadAll(resp.Body)  
  
    if err != nil {  
       return nil, err  
    }  
  
    var geo Location  
    json.Unmarshal(body, &geo)  
  
    return &geo, nil  
}
```

И отправляем не существующий город в сервис, который вернёт нам ошибку 

`geo/geo_test.go`
```Go
func TestGetMyLocationNoCity(t *testing.T) {  
    city := "Londonasdsf"  
    
    _, err := geo.GetLocation(city)  
    
    if !errors.Is(err, geo.ErrorNoCity) {  
       t.Errorf("Ожидалось %v, получение %v", geo.ErrorNoCity, err)  
    }  
}
```

#### Тест погоды

Далее напишем тесткейс для функции погоды

`weather / weather_test.go`
```Go
package weather_test  
  
import (  
    "ZeiZel/weather/geo"  
    "ZeiZel/weather/weather"    
    "strings"    
    "testing"
)  
  
func TestGetWeather(t *testing.T) {  
    expected := "moscow"  
    geoData := geo.Location{  
       City: expected,  
    }  
    format := 3  
  
    result := weather.GetWeather(geoData, format)  
  
    if !strings.Contains(result, expected) {  
       t.Errorf("Ожидалось %v, получение %v", expected, result)  
    }  
}
```

```bash
=== RUN   TestGetWeather
--- PASS: TestGetWeather (0.68s)
PASS

Process finished with the exit code 0
```

#### Ошибки

Нужно переписать функцию получения ошибки, так как сейчас она нам не возвращает ошибку и тяжело будет понять влияние изменения формата на получаемый ответ от сервера

`weather/weather.go`
```Go
// не подходящий формат
var ErrWrongFormat = errors.New("WRONG_FORMAT")

// добавляем в возврат вторым параметром ошибку
func GetWeather(geo geo.GeoData, format int) (string, error) {
	// проверяем формат на валидность 
	if format < 1 || format > 4 {
		return "", ErrWrongFormat
	}
	
	baseUrl, err := url.Parse("https://wttr.in/" + geo.City)
	
	if err != nil {
		fmt.Println(err.Error())
		// ошибка в url
		return "", errors.New("ERROR_URL")
	}
	params := url.Values{}
	params.Add("format", fmt.Sprint(format))
	baseUrl.RawQuery = params.Encode()
	resp, err := http.Get(baseUrl.String())
	if err != nil {
		fmt.Println(err.Error())
		// ошибка запроса
		return "", errors.New("ERROR_HTTP")
	}
	defer resp.Body.Close()
	body, err := io.ReadAll(resp.Body)
	if err != nil {
		fmt.Println(err.Error())
		// ошибка чтения тела
		return "", errors.New("ERROR_READBODY")
	}
	
	// верный результат
	return string(body), nil
}
```

В месте применения функции возвращаем ошибку

`main.go`
```Go
func main() {
	// ...

	// возвращаем ошибку из функции
	weatherData, _ := weather.GetWeather(*geoData, *format)
	fmt.Println(weatherData)
}
```

И далее обновляем один тест и добавляем новый

`weather/weather_test.go`
```Go
package weather_test  
  
import (  
    "ZeiZel/weather/geo"  
    "ZeiZel/weather/weather"    
    "errors"    
    "strings"    
    "testing"
)  
  
func TestGetWeather(t *testing.T) {  
    expected := "Moscow"  
    geoData := geo.Location{  
       City: expected,  
    }  
    format := 3  
  
    // получаем ошибку  
    result, err := weather.GetWeather(geoData, format)  
  
    // проверяем новую полученную ошибку  
    if err != nil {  
       t.Errorf("Пришла ошибка %v", err)  
    }  
  
    if !strings.Contains(result, expected) {  
       t.Errorf("Ожидалось %v, получение %v", expected, result)  
    }  
}  
  
func TestGetWeatherWrongFormat(t *testing.T) {  
    expected := "Moscow"  
    geoData := geo.Location{  
       City: expected,  
    }  
    format := 124  
  
    _, err := weather.GetWeather(geoData, format)  
  
    if !errors.Is(err, weather.ErrWrongFormat) {  
       t.Errorf("Ожидалось %v, получение %v", weather.ErrWrongFormat, err)  
    }  
}
```

### Как не потерять причину ошибки

Теперь `GetWeather` уже возвращает `(string, error)`. Посмотрим ещё раз на `ERROR_HTTP`. По этой строке в `main` мы уже не узнаем, что произошло с запросом. А если вернём просто `err`, то как поймём, для какого города не смогли получить погоду?

```go
result, err := request(context.Background(), baseUrl.String())
if err != nil {
	return "", fmt.Errorf("прогноз для %s: %w", geo.City, err)
}
return result, nil
```

`%w` оставил нам исходную ошибку внутри новой. Если написать `%v`, то в консоли увидим то же самое, но проверить исходную причину через `errors.Is` уже не сможем.

Допустим, мы хотим повторить запрос при 503. Парсить для этого текст из `fmt.Errorf`? Достаточно, чтобы ошибка сама хранила статус.

`weather / errors.go`
```go
type StatusError struct {
	Code int
}

func (e *StatusError) Error() string {
	return fmt.Sprintf("погода: HTTP %d", e.Code)
}
```

`error` - это интерфейс с одним методом `Error() string`. Поэтому в проверке статуса внутри `request` можем вернуть `return "", &StatusError{Code: resp.StatusCode}`. Дальше обернём ошибку с названием города, как выше.

`main.go`
```go
var status *weather.StatusError
switch {
case errors.Is(err, weather.ErrWrongFormat):
	fmt.Println("Выберите формат от 1 до 4")
case errors.As(err, &status) && status.Code == http.StatusServiceUnavailable:
	fmt.Println("Сервис временно недоступен")
case err != nil:
	fmt.Println(err)
}
```

`Is` проверяет, есть ли в цепочке нужная ошибка. Именно поэтому `ErrWrongFormat` мы создали один раз. Два вызова `errors.New("WRONG_FORMAT")` дадут разные ошибки. `As` находит подходящий тип и записывает найденную ошибку в `status`. Передаём адрес **переменной**, в которую надо положить указатель. Обе проверки работают и с ошибками, объединёнными через [[#Как дописать в файл|errors.Join]]. Выводить ошибку достаточно один раз там, где мы решили, что с ней делать.

### Группы тестов

С помощью `testing.Run` мы можем запустить функцию с тестом. Это сильно может нам помочь, чтобы сразу занести все пограничные значения определённых данных

`weather / weather_test.go`
```Go
package weather_test  
  
import (  
    "ZeiZel/weather/geo"  
    "ZeiZel/weather/weather" 
    "errors"   
    "strings"  
    "testing"
)  
  
func TestGetWeather(t *testing.T) {  
    expected := "Moscow"  
    geoData := geo.Location{  
       City: expected,  
    }  
    format := 3  
  
    // получаем ошибку  
    result, err := weather.GetWeather(geoData, format)  
  
    // проверяем новую полученную ошибку  
    if err != nil {  
       t.Errorf("Пришла ошибка %v", err)  
    }  
  
    if !strings.Contains(result, expected) {  
       t.Errorf("Ожидалось %v, получение %v", expected, result)  
    }  
}  

// все возможные варианты тесткейсов
var testCases = []struct {  
    name   string  
    format int  
}{  
    {name: "Big format", format: 147},  
    {name: "0 format", format: 0},  
    {name: "Minus format", format: -1},  
}  
  
func TestGetWeatherWrongFormat(t *testing.T) {  
	// проходимся по доступным тесткейсам
    for _, tc := range testCases {  
	   // вызываем вложенную анонимную функцию с тесткейсом
       t.Run(tc.name, func(t *testing.T) {  
          expected := "Moscow"  
          geoData := geo.Location{  
             City: expected,  
          }  
            
          _, err := weather.GetWeather(geoData, tc.format)  
            
          if !errors.Is(err, weather.ErrWrongFormat) {  
             t.Errorf(
	             "Ожидалось %v, получение %v", 
	             weather.ErrWrongFormat, 
	             err,
	        )  
          }  
       })  
    }  
}
```



---
# Эксперт

## Введение

Почему выбирают разработку бэкэнда на GO?

1. Он крайне производителен
   ![](../../_png/Pasted%20image%2020260412172740.png)
2. У него широкая стандартная библиотека и множество удобных инструментов, которые включают: валидацию, ORM, работу с env, криптографию, горутины и http
   ![](../../_png/Pasted%20image%2020260412172854.png)
3. Достаточно простое определение роутинга
   ![](../../_png/Pasted%20image%2020260412172959.png)
4. Горутины
   ![](../../_png/Pasted%20image%2020260412173043.png)

## Работа под капотом

### Что внутри программмы Go

Создадим проект

```bash
go mod init ZeiZel/go-adv
```

Далее добавим в него базовый файл

`go.mod`
```Go
module ZeiZel/gomple

go 1.26
```

`main.go`
```Go
package main

import "fmt"

func main() {
	fmt.Println("Привет")
}
```

И соберём

```bash
go build .
```

И после запуска наше приложение запустится даже без Go на устройстве

```bash
> ./main

Привет
```

В итоге мы получим файл, который будет весить от 2 мегабайт, несмотря на то, что наш оригинальный файл весил не более 2кб  

![](../../_png/Pasted%20image%2020260412192351.png)

И такой размер у итогового приложения за счёт нескольких компонентов: 

- Runtime - весь необходимый набор для запуска приложения без Go
	- Планировщик
	- Сборщик мусора
	- Аллокатор памяти
- Стандартная библиотека - базовые функции из библиотеки
- Отладочная информация - в крайне малом размере информация для возможности отладки

![](../../_png/Pasted%20image%2020260412192413.png)

### Модель памяти

Модель памяти - это структурные блоки, которыми оперирует рантайм приложения, куда он сохраняет данные

![](../../_png/Pasted%20image%2020260412192448.png)

#### Константы/Инструкции

Занимают меньше всего места и хранят статический контент

![](../../_png/Pasted%20image%2020260501170659.png)

#### Stack

Это область непосредственного выполнения наших инструкций, которая хранит процесс выполнения кода. 

![](../../_png/Pasted%20image%2020260501170818.png)

- Каждая функция выполняется в рамках своего frame. 
- он может дополнять свою память из heap, то есть стек возьмёт столько памяти, сколько ему нужно для выполнения задачи
- Стеков может быть несколько - на каждую горутину по одному стеку

![](../../_png/Pasted%20image%2020260412193109.png)

#### Heap

самая большая часть памяти, которая имеет неограниченный размер и хранит struct, array и прочее (и некоторые pointers)

![](../../_png/Pasted%20image%2020260501170725.png)

### Stack frames

Работа стек фрейма на примере простого приложения Go. 

Мы имеем переменную `x`, которая умножается надвое и кладётся в переменную `y`, а потом выводится результат.

Первым шагом, у нас создаётся фрейм с функцией `main`, которая присваивает в переменную `x` число 10.

![](../../_png/Pasted%20image%2020260501171537.png)

Вторым шагом, стек поинтер уже проваливается в следующий стек, так как нам нужно выполнить операцию и получить новое значение от `x`

![](../../_png/Pasted%20image%2020260501171811.png)

Третьим шагом, мы уже получили нужное значение, вернули поинтер на `main`, положили результат в переменную `y`. Старый фрейм сразу не удалился, так как памяти в стеке достаточно.

![](../../_png/Pasted%20image%2020260501171919.png)

Далее мы опять переходим в новый фрейм с переданным значением для вывода 

![](../../_png/Pasted%20image%2020260501171946.png)

### Heap

>[!note] В Go нам не нужно задумываться, где находится наша переменная. Язык сам определит самое эффективное место её расположения через `escape mechanism` 

Опишем небольшой пример приложения со структурой и выводом этой структуры

`main.go`
```Go
package main

import "fmt"

type User struct {
	Name string
}

func main() {
	user := &User{
		Name: "Вася",
	}
	fmt.Println(user)
}
```

И для того, чтобы посмотреть подробно на работу приложения, мы можем передать `-gcflags` (флаги компилятора), где укажем флаги для отображения движения данных. 
В результате будет выведено, что структура `User` escapes в наш Heap

```bash
> go run -gcflags '-m -l' ./main.go 

# command-line-arguments
./main.go:10:10: &User{...} escapes to heap
./main.go:13:13: ... argument does not escape
&{Вася}
```

### Pointer на heap

В некоторых случаях Pointer не уходит в heap, а остаётся в стеке. 

Например, в данном случае, когда pointer является цельным значением и получается в рамках фрейма функции, то pointer не уйдёт в Heap

`main.go`
```Go
package main

func main() {
	age := 18
	agePointer := &age
	canDrink(*agePointer)
}

func canDrink(age *int) bool {
	return *age >= 18
}
```

```bash
> go run -gcflags '-m -l' ./main.go 

# command-line-arguments
./main.go:9:15: age does not escape
```

А уже в случае, когда мы получаем значение переменной в рамках другой функции, мы получим уведомление, что эта переменная ушла в Heap

`main.go`
```Go
package main

func main() {
	age := getAge()
	canDrink(age)
}

func canDrink(age *int) bool {
	return *age >= 18
}

func getAge() *int {
	age := 18
	return &age
}
```

```bash
> go run -gcflags '-m -l' ./main.go 

# command-line-arguments
./main.go:13:2: moved to heap: age
./main.go:8:15: age does not escape
```

Сначала мы вызываем `main`, в котором находится наша переменная с указателем с дефолтным значением

![](../../_png/Pasted%20image%2020260502102344.png)

Далее мы проваливаемся в следующий фрейм, где получаем значение

![](../../_png/Pasted%20image%2020260502102433.png)

И после того, как поинтер уже перешёл на начало новой функции

![](../../_png/Pasted%20image%2020260502102512.png)

Старый фрейм функции `getAge`, которая уже исполнилась, вымещается новой `canDrink`, что влечёт за собой вымещение переменной в Heap

![](../../_png/Pasted%20image%2020260502102535.png)

### Go allocator

Аллокация памяти - одна из фундаментальных частей рантайма любого языка, решение проблемы которой определяет его производительность

Некоторые проблемы: 

- Ячейки сформированной памяти освобождаются неравномерно и нужно их дефрагментировать
- При частом добавлении новых переменных, каждый раз выполняется выделение дополнительной памяти

![](../../_png/Pasted%20image%2020260502110454.png)

Вместо выделения памяти под каждую переменную, Go выделяет Arena структуру, которая в зависимости от системы варьируется от 4 до 64 мегабайт. 

Каждая Arena делится на pages - маленькие страницы под будущие данные 

Так как переменные различаются по размеру, то все страницы находятся в виде последовательности в рамках mspan, которые хранят свои типы данных. То есть, если у нас удаляется переменная в 4 байта, то на её место будет подставлена ровно такая же переменная 4 байта в mspan, который отвечает за 4ёхбатовые переменные.

![](../../_png/Pasted%20image%2020260502111009.png)

### Пример с Reader

Именно способ выделения памяти и её перевод в Heap влияет на интерфейсы, которые реализованы в стандартных библиотеках языка. 

Стандартный интерфейс Reader получает на вход байты, а на выходе количество прочитанных байт и ошибку, если есть. 
Если прибегнуть к гипотетическому интерфейсу, где мы возвращаем сразу байты и ошибку, то после выхода из Reader, мы перенесём возврат переменной в кучу. 

`main.go`
```Go
package main

// стандартный интерфейс
type Reader interface {
	Read(p []byte) (n int, err error)
}

// гипотетический
type Reader2 interface {
	Read() (p []byte, err error)
}
```

### Работа GC

Garbage Collector - сборщик мусора - это механизм, который выполняет сборку неиспользуемых переменных и выбрасиывает их из памяти самостоятельно.

Он чуть проще, чем в том же V8 и не имеет поколений, но нацелен на работу с горутинами. 

#### Stack

Каждый новый фрейм сначала перезаписывает старый, а потом начинает выполняться 

![](../../_png/Pasted%20image%2020260502115848.png)

#### Heap

На данные из кучи у нас всегда ведёт ссылка. Уже для этих данных нам нужен GC, чтобы определить актуальность данных, которые находятся в куче и удалить их за ненадобностью. 

![](../../_png/Pasted%20image%2020260502120012.png)

##### Предполагаемое решение

Самый базовый вариант решения проблемы с ссылками - это подсчёт ссылок на элемент. Если ссылки есть, то можно очищать ненужные объекты. 

![](../../_png/Pasted%20image%2020260502121143.png)

Однако мы гарантированно столкнёмся с проблемой, что объект будет находиться в круговой зависимости от других объектов и удалить его будет нельзя. 

![](../../_png/Pasted%20image%2020260502121155.png)

##### Mark-sweep

Поэтому для решения этой проблемы применяют mark-sweep подход, когда проверяют доступность ссылки через дочерние объекты до корневого. Если от корневого до целевого невозможно дойти, то непомеченные объекты удаляются.

![](../../_png/Pasted%20image%2020260502121227.png)

##### Tri-color mark

В Go применяется трёхцветный Mark and Sweep. 

Изначально, все объекты помечаются белыми маркерами. 

![](../../_png/Pasted%20image%2020260502121301.png)

Затем выполняется первая проходка от корневого объекта и элементы помещаются в серую зону (до них есть доступ)

![](../../_png/Pasted%20image%2020260502121405.png)

Потом серые элементы помещаются чёрным макером и происходит поиск их дочерних элементов, которые помечаются так же серым макером.

![](../../_png/Pasted%20image%2020260502121418.png)

Цикл заканчивается, когда серым макером не помечено никаких элементов. Белые элементы очищаются из памяти, а чёрные остаются. 

![](../../_png/Pasted%20image%2020260502121446.png)

##### Последовательность в Go

1. Приложение замораживается и все процессы доходят до safe-point, включая горутины
2. Включается Write барьер (работает только чтение в приложении). Сейчас происходит Mark всех переменных в цикле и разделение на белые и чёрные точки. 
3. Далее приложение останавливается полностью и очищаются все кэши из Heap. 
4. Выключается Write барьер, запускается мир и завершается очистка Heap. 

![](../../_png/Pasted%20image%2020260502121610.png)



## Concurrency

### Что такое Gorutine

В реальном мире наши задачи часто не требуют выполнения друг за другом. Если мы представим страницу главной, где мы получаем пользователя, посты и баланс, то нам не обязательно делать это друг за другом, так как это разные данные.

![](../../_png/Pasted%20image%2020260502145721.png)

Вместо этого, мы можем конкурентно выполнять все эти операции. То есть запустить их вместе и они частично будут выполняться. 

![](../../_png/Pasted%20image%2020260502145735.png)

Concurrency - конкурентное выполнение задач. Пока одна горутина ждёт ответ, другая может обрабатывать уже полученные данные. Для этого хватит и одного потока.

Parallelism - одновременное выполнение задач, например, на двух ядрах. Конкурентный код может выполняться и параллельно.

![](../../_png/Pasted%20image%2020260502145815.png)

И главным преимуществом Goroutine над обычными тредами в ОС заключается в том, что первые - крайне легковесны. Go создаёт легковесный поток

![](../../_png/Pasted%20image%2020260502145940.png)

### Запуск Gorutine

Запускается функция в отдельной горутине через ключевое слово `go`

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
    go fmt.Println("Привет из main через goroutine")  
    go printHi()  
    fmt.Println("Привет из main")  
}  
  
func printHi() {  
    fmt.Println("Привет из printHi через goroutine")  
}
```

Однако результат этих функций выведен не будет из-за одного правила: если завершается выполнение функции main в основном потоке, то Go не будет дожидаться окончания выполнения остальных горутин. 

```bash
> go run ./main.go 

Привет из main
```

И чтобы у нас заработал вывод из горутин, нам нужно добавить хотя бы секундное ожидание основного потока перед закрытием операции. 

`main.go`
```Go
package main  
  
import "fmt"  
  
func main() {  
    go fmt.Println("Привет из main через goroutine")  
    go printHi()  
    fmt.Println("Привет из main")  
	time.Sleep(time.Second)
}  
  
func printHi() {  
    fmt.Println("Привет из printHi через goroutine")  
}
```

```bash
> go run ./main.go 

Привет из main
Привет из main через goroutine
Привет из printHi через goroutine
```

#### Ускорение работы

Реализуем пример отправки 10 конкуррентных запросов на google.com и получение ответных статус кодов

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "net/http"    
    "time"
)  
  
func main() {  
    t := time.Now()  

	// конкуррентно запускаем выполнение всех запросов
    for i := 0; i < 10; i++ {  
       go getHttpCode()  
    }  
  
	// ожидаем выыполнение всех запросов
    time.Sleep(time.Millisecond * 1200) 
    
	// выводим разницу времени от Now до текущего момента через Since  
    fmt.Println(time.Since(t))  
}  
  
func getHttpCode() {  
    resp, err := http.Get("https://google.com")  
  
    if err != nil {  
       fmt.Printf("Ошибка: %s\n", err.Error())  
       return
    }
  
    defer resp.Body.Close()
    fmt.Printf("Статус код: %d\n", resp.StatusCode)
}
```

### WaitGroup

Но гадать со `Sleep`, сколько будут выполняться запросы, неудобно. Для этого в Go применяют `WaitGroup` из пакета `sync`. По сути это счётчик задач, завершения которых мы хотим дождаться.

Начнём с трёх методов

1. `Add(1)` - увеличиваем счётчик до запуска горутины
2. `Done()` - уменьшаем его на единицу
3. `Wait()` - блокируем вызвавшую горутину, пока счётчик не станет равным 0

Если `wg` будет содержать каунтер >0 и он не разрезолвится, то функция будет висеть вечно. 

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "net/http"    
    "sync"    
    "time"
)  
  
func main() {  
    t := time.Now()  
  
    var wg sync.WaitGroup  
  
    for i := 0; i < 10; i++ {  
       wg.Add(1)  
       go func() {  
          getHttpCode()  
          wg.Done()  
       }()  
    }  
  
    wg.Wait()  
  
    fmt.Println(time.Since(t))  
}  
  
func getHttpCode() {  
    resp, err := http.Get("https://google.com")  
  
    if err != nil {  
       fmt.Printf("Ошибка: %s\n", err.Error())  
       return  
    }  
  
    defer resp.Body.Close()
    fmt.Printf("Статус код: %d\n", resp.StatusCode)
}
```

И теперь после выполнения всех операций `wg.Wait()` вернёт управление в `main`.

```bash
> go run ./main.go 

Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200
Статус код: 200

1.262261042s
```

### WaitGroup.Go

Давайте теперь перенесём обработку ошибки внутрь анонимной функции. Если мы на ошибке сделаем `return` до `wg.Done()`, то кто уменьшит счётчик? Все запросы уже могут завершиться, а `main` так и останется на `wg.Wait()`.

Для начала поправим наш цикл.

```go
for range 10 {
	wg.Add(1)
	go func() {
		defer wg.Done()
		getHttpCode()
	}()
}
wg.Wait()
```

`Add` делаем до запуска. Если перенесём внутрь, то `Wait` может увидеть 0 ещё до того, как первая горутина успела увеличить счётчик. И вот теперь каждый раз для одного вызова `getHttpCode` мы пишем одну и ту же обвязку.

Начиная с Go 1.25 у [[#WaitGroup|WaitGroup]] появился [метод Go](https://pkg.go.dev/sync#WaitGroup.Go). Поменяем весь цикл на такой.

```go
var wg sync.WaitGroup
for range 10 {
	wg.Go(getHttpCode)
}
wg.Wait()
```

Передали саму функцию без `()`. `wg.Go` сам учтёт задачу, запустит её в отдельной горутине и уберёт из группы после возврата. Дописывать `go` перед `wg.Go` или вызывать внутри ещё один `Done` не нужно. Во втором случае можем получить `panic: sync: negative WaitGroup counter`.

Если у функции есть аргументы, оборачиваем её в `wg.Go(func() { ping(address) })`. Переданная функция не должна паниковать. Ошибки и результаты `Wait` нам не вернёт. С этим разберёмся в каналах.

Группу после первого использования не копируем. Если нужно передать её в функцию, передаём `&wg`. Новую независимую пачку запросов на этой же группе запускаем после возврата всех предыдущих `Wait`.

### Гонка данных

А что, если вместо вывода всех статусов мы хотим узнать, сколько запросов успели обработать? Давайте на время выкинем сеть, чтобы точно знать, сколько должно получиться.

`main.go`
```go
package main

import (
	"fmt"
	"sync"
)

func main() {
	var wg sync.WaitGroup
	count := 0
	for range 2 {
		wg.Go(func() {
			for range 10000 {
				count++
			}
		})
	}
	wg.Wait()
	fmt.Println(count)
}
```

Ожидаем 20000. Запускаем несколько раз. Можем получить и 20000, и меньше. Как проверить, что есть проблема, если у нас каждый раз выводится правильное число?

```bash
go run -race .
go test -race -count=10 ./...
```

```text
WARNING: DATA RACE
```

Что делает `count++`? Условно, первая горутина прочитала 5. Вторая тоже прочитала 5. Обе прибавили единицу и обе записали 6. Обработали два запроса, а в счётчик добавили один.

Мы же поставили `wg.Wait()`! Да, `main` дождётся **обеих** горутин перед выводом. А где мы сказали второй горутине подождать, пока первая изменит значение?

Гонка данных возникает, когда горутины обращаются к одному участку памяти, хотя бы одна пишет и эти обращения не упорядочены синхронизацией. Детектор проверяет только реально выполненный код. Если тест ни разу не дошёл до конкурентной записи, то и предупреждения мы можем не получить.

### Mutex и RWMutex

Вынесем счётчик в отдельную структуру и сделаем так, чтобы в один момент его могла менять только одна горутина.

```go
type Counter struct {
	mu sync.Mutex
	n  int
}

func (c *Counter) Inc() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.n++
}

func (c *Counter) Value() int {
	c.mu.Lock()
	defer c.mu.Unlock()
	return c.n
}
```

Теперь в `main` заменим `count := 0` на `var count Counter`, `count++` на `count.Inc()`, а в конце выведем `count.Value()`. Снова запустим с `-race`. Получим 20000.

Почему у обоих методов получатель `*Counter`? Если скопируем структуру, то скопируем и сам замок. У каждого будет свой `Mutex`. После начала использования мьютекс копировать нельзя.

Допустим, мы раз в секунду запрашиваем значение для статистики. Пока `Value` читает число, другой читатель тоже ждёт. Зачем? Если заменим тип поля на `sync.RWMutex`, то сможем поменять чтение.

```go
func (c *Counter) Value() int {
	c.mu.RLock()
	defer c.mu.RUnlock()
	return c.n
}
```

Теперь одновременно могут читать несколько горутин. Для изменения по-прежнему нужны `Lock` и `Unlock`. На одном числе выигрыш сомнительный. Дальше в [[#Block_mutex profiling]] посмотрим, где на самом деле тратим время.

Если считаем по каждому URL через `map[string]int`, защищаем тем же мьютексом все обращения к общей map, включая чтение при возможной записи. Сам HTTP запрос выполняем **до** захвата блокировки. А вот проверку лимита и увеличение счётчика под этим лимитом нужно сделать под одним `Lock`. Иначе обе горутины могут успеть пройти проверку. Для отдельных операций с ключами есть ещё `sync.Map`, но два последовательных вызова `Load` и `Store` сами по себе не сделают увеличение счётчика атомарным. Для простого счётчика есть `atomic.Int64`, а дальше попробуем вообще оставить подсчёт одной горутине.

### Планировщик

В Go мы работаем только с горутинами. Мы не обращаемся напрямую к треду ОС или процессору. За нас все вопросы решает планировщик. 

- M - физические Thread, на котором выполняются операции
- P - абстрактный процессор, который выполняет операции горутин и основного потока
- G - горутина

![](../../_png/Pasted%20image%2020260502164332.png)

Когда у нас только 1 поток, то все горутины выстраиваются в LocalRunQueue. То есть все горутины ожидают, пока им выделят какое-то процессорное время. 

![](../../_png/Pasted%20image%2020260502165656.png)

Если потоков много, то эта схема эскалируется на количество очередей

![](../../_png/Pasted%20image%2020260502165917.png)

Однако мы можем попасть в такую ситуацию, что наш Thread может быть заблокирован каким-то системным вызовом. Если syscall проходит достаточно долго, то планировщик открепляет этот Thread. 

Для этого и нужно разделять понятие процессора и треда, потому что процессор горутин - это отдельная система, которую можно переместить на другой тред. 

![](../../_png/Pasted%20image%2020260502170038.png)

Так как создание нового треда - это крайне ресурсоёмкая операция, то у планировщика в запасе есть несколько доступных тредов (если таковые ресурсы есть на устройстве), на которые можно переместить процессоры с подвисшими горутинами. 

![](../../_png/Pasted%20image%2020260502170137.png)

За отслеживанием жизни треда следит sys(tem)mon(itor)

![](../../_png/Pasted%20image%2020260502170617.png)

В итоге наша структура выглядит следующим образом: 

- У нас есть M (Thread) от ОС
- P (Процессор операций), который работает в рамках Thread
- G (горутины), которые выполняются процессором
- Sysmon следит за состоянием Thread
- Если Thread выходит из строя, то: 
	- Если есть дополнительные, то берёт их из Thread Pool
	- Если нет дополнительных, то все подвисшие горутины отправляются в GlobalRunQueue, откуда потом разбираются процессорами 

![](../../_png/Pasted%20image%2020260502170749.png)

### Цикл планировщика

Цикл работы планировщика описан в исходном коде Go:

1. Сначала мы берём из GlobalRunQueue свободные горутины 1/61 часть времени работы. 
	1. 1/61 - самый эффективный вариант выделения времени на горутины
	2. Мы ищем сначала глобальные, так как локальные могут появляться достаточно часто и постоянно, что будет приводить к застаиванию глобальных горутин
2. Если глобальных нет, то мы проверяем локальные горутины
3. Если не найдены локальные, то пытаемся забрать горутины из другого процессора (repeats 4 times and next step)
4. Если в другом процессоре нет, то берём горутины из глобальной очереди
5. Если нет глобальной очереди, то открываем доступ к коллингу из сети

![](../../_png/Pasted%20image%2020260502171325.png)

#### Stealing

Кража работы - это отдельный механизм, который заставляет не простаивать треды пустующими без работы, а стягивать их из других процессоров. 

Повторяется 4 раза, а потом переходит к следующему шагу. 

![](../../_png/Pasted%20image%2020260502172135.png)

#### Network poller

Когда мы доходим до последнего этапа, то мы уже подходим к отдельному механизму планировщика, который выполняет работу с подключением к сети

![](../../_png/Pasted%20image%2020260502172347.png)

У планировщика есть модуль NetPoll, который отвечает за работу с сетью. 

![](../../_png/Pasted%20image%2020260502173502.png)

Если нашей горутине нужно сделать сетевой запрос, то она отгружается в отдельный Thread, в который планировщик кладёт горутины, совершающие сетевые запросы. 

NetPoll работает подобно Event Loop из движка V8.

![](../../_png/Pasted%20image%2020260502173538.png)

#### Переключения

До версии 1.13, время выполнения горутин в Go могло быть непредсказуемым. Весь поток мог встать из-за тяжёлой операции в отдельной горутине. 

Раньше такую проблему решали ручным переключением потоков. Но это, скорее, анти-паттерн, который говорит о не до конца корректной реализации. 

Сейчас же есть чёткие маркеры, когда Go начинает переключать поток, чтобы не лочить выполнение более легковесных горутин: если горутина выполняется больше 10 мс, то мы доходим до safe-point и закидываем эту горутину в конец LocalRunQueue, затем же берём следующую и выполняем её. 

![](../../_png/Pasted%20image%2020260502174000.png)

#### WaitQueue

Так же у нас есть очередь WaitQueue, в которую попадают горутины, которые ожидают результата выполнения других горутин. 

![](../../_png/Pasted%20image%2020260502174707.png)

Так же у нас есть возможность задать ограничения по Threads, но, опять же, ручное задание таких значений накладывает ограничения на приложение и повышает сложность его поддержки. 

### Channels

Channels - каналы, через которые мы можем передавать значения между горутинами и синхронизировать их работу.

![](../../_png/Pasted%20image%2020260502181311.png)

Особенности: 

- каналы могут быть буферизированными (с ограничением на количество сообщений в буфере) и небуферизированными (передача напрямую получателю)
- они полностью горутино-безопасны
- имеют вид очереди FIFO
- горутины ждут чтение и запись из канала

#### Работа канала

Каждый канал имеет свою таблицу параметров: буферы, индекс отправки, индекс получения, тип данных канала (они принимают только один тип данных для общения)

![](../../_png/Pasted%20image%2020260502185533.png)

Когда мы кладём в наши буферы сообщения, мы инкрементируем `sendx` (send index)

![](../../_png/Pasted%20image%2020260502185707.png)

После последней ячейки индекс возвращается в начало буфера. Если все ячейки заняты, новая запись подождёт, пока освободится место.

![](../../_png/Pasted%20image%2020260502185744.png)

После прочтения данных из канала, мы инкрементируем `recx` (receive index) и буффер под 0 индексом становится пустым

![](../../_png/Pasted%20image%2020260502185836.png)

### Создание канала

Каналы описываются структурой `chan` по определённому типу (например, `int`). 

Запись и чтение из канала описывается оператором `<-`.

Основной особенностью канала является то, что основной поток будет ожидать чтения из канала и использовать `Sleep` или `WaitGroup` - не нужно.

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "net/http")  
  
func main() {  
	// создаём канал
    code := make(chan int)  
    go getHttpCode(code)  
	// читаем из канала
    <-code  
}  
  
// передаём канал как аргумент
func getHttpCode(codeCh chan int) {  
    resp, err := http.Get("https://google.com")  
  
    if err != nil {  
       fmt.Printf("Ошибка: %s\n", err.Error())  
       return  
    }  
  
    defer resp.Body.Close()
    fmt.Printf("Статус код: %d\n", resp.StatusCode)
  
	// запись в канал
    codeCh <- resp.StatusCode  
}
```

Обрати внимание на ошибку запроса. В этом случае мы выйдем из `getHttpCode`, ничего не отправив. Получатель так и останется ждать на `<-code`. Дальше при обработке ошибок и в [[#Select]] разберём, как передавать оба результата.

### Чтение данных

Запись результата канала в переменную выглядит таким образом:  

```Go
func main() {
	code := make(chan int)
	
	go getHttpCode(code)
	
	// записываем результат в переменную
	res := <-code
	
	// выводим
	fmt.Printf("Код: %d\n", res)
}
```

Если мы запишем ожидание выполнения кода таким образом, то мы столкнёмся с тем, что выведем только первое выполнение горутины и остальные дожидаться не будем

```Go
func main() {
	code := make(chan int)
	
	for i := 0; i < 10; i++ {
		go getHttpCode(code)
	}
	
	res := <-code
	
	// выводим
	fmt.Printf("Код: %d\n", res)
}
```

Либо доставать каждое сообщение из канала по отдельности :)

```Go
func main() {
	code := make(chan int)
	
	for i := 0; i < 10; i++ {
		go getHttpCode(code)
	}
	
	res := <-code
	res1 := <-code
	res2 := <-code
	res3 := <-code
	res4 := <-code
	res5 := <-code
	res6 := <-code
	<-code
	<-code
	<-code
	<-code
	
	// выводим
	fmt.Printf("Код: %d\n", res)
}
```

Поэтому, чтобы обработать все сообщения, по каналу мы можем проходиться через конструкцию `range` 

`main.go`
```Go
package main

import (
	"fmt"
	"net/http"
)

func main() {
	code := make(chan int)
	
	for i := 0; i < 10; i++ {
		go getHttpCode(code)
	}
	
	for res := range code {
		fmt.Printf("Код: %d\n", res)
	}
}

func getHttpCode(codeCh chan int) {
	resp, err := http.Get("https://google.com")
	
	if err != nil {
		fmt.Printf("Ошибка %s", err.Error())
		return
	}
	
	defer resp.Body.Close()
	codeCh <- resp.StatusCode
}
```

Однако при такой записи, мы будем вечно ожидать выполнения range и никогда не выйдем из приложения, так как мы не знаем про то, когда остановиться. 

```bash
> go run ./main.go 

Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200

# процесс продолжается
```

Для решения этой проблемы, существует механизм закрытия каналов

### Закрытие канала

Для закрытия канала используется функция `close`. 

Чтобы реализовать закрытие канала и дождаться выполнения всех горутин, нам понадобится связка самих Goroutine + `close` + `WaitGroup`

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "net/http"    
    "sync"
)  
  
func main() {  
    code := make(chan int)  

    var wg sync.WaitGroup  

    for i := 0; i < 10; i++ {  
	   // добавляем в очередь каунтер+1
       wg.Add(1)
       // ожидаем в отдельной горутине выполнения операции
       go func() {
          getHttpCode(code)  
          wg.Done()  
       }()  
    }  

	// выносим в отдельную горутину ожидание окончания счётчика и закрытие канала
	// делается это для того, чтобы сразу не закрывать канал и не блокировать основной поток
	// Wait - блокирует дальнейшее выполнение потока, а значит и откладывает `close`
    go func() {  
       wg.Wait()  
       close(code)  
    }()  
  
	// в основном потоке делаем вывод всех данных
    for res := range code {  
       fmt.Printf("Код: %d\n", res)  
    }  
}  
  
func getHttpCode(codeCh chan int) {  
    resp, err := http.Get("https://google.com")  
  
    if err != nil {  
       fmt.Printf("Ошибка: %s\n", err.Error())  
       return  
    }  
  
    defer resp.Body.Close()
    codeCh <- resp.StatusCode
}
```

И теперь наше приложение выйдет, так как канал закроется

```bash
> go run ./main.go 

Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
Код: 200
```

#### Направление и буфер канала

У `getHttpCode` есть одна задача - положить статус в канал. Зачем мы даём ему ещё и возможность читать оттуда статусы других запросов? Поменяем сигнатуру.

```go
func getHttpCode(codeCh chan<- int) {
	// ...
}
```

Попробуем сделать `<-codeCh` и получим `cannot receive from send-only channel`. Для функции вывода, наоборот, оставим только чтение.

```go
func printCodes(codes <-chan int) {
	for code := range codes {
		fmt.Println(code)
	}
}
```

В обе функции можем передать обычный `chan int`. Обратно расширить права однонаправленного канала нельзя. В `printCodes` теперь даже `close(codes)` не скомпилируется.

А что произойдёт, если записать статус и прочитать его в той же горутине?

```go
codes := make(chan int)
codes <- 200
fmt.Println(<-codes)
```

Мы даже не дойдём до `Println`. У небуферизированного канала отправитель должен встретиться с получателем. Дадим нашему каналу место под два ответа.

```go
codes := make(chan int, 2)
codes <- 200
codes <- 0
fmt.Println(len(codes), cap(codes)) // 2 2
close(codes)
for range 3 {
	code, ok := <-codes
	fmt.Println(code, ok)
}
```

```text
200 true
0 true
0 false
```

Третья запись до чтения заблокировалась бы. Через `len` мы узнали, сколько значений сейчас лежит в буфере, а через `cap` - сколько туда помещается. При нескольких горутинах к моменту следующей операции `len` уже может поменяться.

`close` сказал, что новых значений больше не будет. Сначала мы дочитали буфер, только потом получили нулевое значение и `false`. Вот почему по одному нулю мы не смогли бы определить конец. `range` за нас проверяет этот `ok`.

При повторном закрытии и отправке в закрытый канал получим панику. Закрываем со стороны отправителя. Если их несколько, дожидаемся всех через `Wait`, как выше. Если мы ждём один ответ и уже его получили, закрывать канал для освобождения памяти не требуется.

#### Сигнал без данных

Хотим запустить сразу несколько проверок, но только после того, как загрузили конфиг.

```go
start := make(chan struct{})
var wg sync.WaitGroup
for i := range 3 {
	wg.Go(func() {
		<-start
		fmt.Println("Проверка", i)
	})
}
fmt.Println("Конфиг загружен")
close(start)
wg.Wait()
```

Если бы мы отправили `start <- struct{}{}` один раз, то продолжила бы работу только одна горутина. Закрытие разблокирует всех, в том числе тех, кто подойдёт к чтению позже. Порядок вывода номеров не гарантирован.

#### Сумма Slice

Достаточно часто наши тяжёлые математические операции придётся разбивать на горутины, чтобы процессорное время не проставивало без дела. Максимально эффективное использование выделенных ресурсов - наша основная цель. 

Обработаем массив из 12 значений в трёх горутинах.

`main.go`
```Go
package main  
  
import "fmt"  

// операция для суммироваия значений
func sumPart(arr []int, ch chan int) {  
    var sum int  
  
    for _, value := range arr {  
       sum += value  
    }  
  
    ch <- sum  
}  
  
var arr = []int{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12}  
var numOfGoroutines = 3  
  
func main() {  
    sumCh := make(chan int)  

	// размер каждой партиции, с которой будет работать горутина
    partitionSize := len(arr) / numOfGoroutines  
  
	// создаём три горутины с задачами
    for i := 0; i < numOfGoroutines; i++ {  
       start := i * partitionSize  
       end := start + partitionSize  
       go sumPart(arr[start:end], sumCh)  
    }  
  
    totalSum := 0  

	// и проходимся по каналу 3 раза
    for i := 0; i < numOfGoroutines; i++ {
	   // за счёт операции ожидания получения значения из канала, поток будет останавливаться и дожидаться получения очередного значения
	   // но а сам основной поток закроется за счёт того, что операция получения выполняется всего 3 раза
       totalSum += <-sumCh  
    }  
  
    fmt.Printf("Всего: %d\n", totalSum)  
}
```

И в результате мы получим итог и закроем выполнение основного потока. 

```bash
> go run ./main.go 

Всего: 78
```

### Обработка ошибок

Чтобы обрабатывать ошибки из нескольких горутин, для начала реализуем отдельный канал, который будет возвращать ошибку из определённой горутины.

Например, создадим файл с ссылками. Одна из ссылок будет иметь неправильный протокол. 

`url.txt`
```txt
https://google.com
https://purpleschool.ru
htts://ya.ru
```

Далее реализуем небольшое приложение, которое будет брать ссылки из файла и пинговать. 

`main.go`
```Go
package main

import (
	"flag"
	"fmt"
	"net/http"
	"os"
	"strings"
)

func ping(url string, respCh chan int, errCh chan error) {
	resp, err := http.Get(url)
	
	if err != nil {
		errCh <- err
		return
	}
	
	defer resp.Body.Close()
	respCh <- resp.StatusCode
}

func main() {
	path := flag.String("file", "url.txt", "path to URL file")
	flag.Parse()
	
	file, err := os.ReadFile(*path)
	
	if err != nil {
		panic(err.Error())
	}
	
	urlSlice := strings.Split(string(file), "\n")
	
	respCh := make(chan int)
	errCh := make(chan error)
	
	for _, url := range urlSlice {
		go ping(url, respCh, errCh)
	}
	
	for i := 0; i < len(urlSlice); i++ {
		errRes := <-errCh
		fmt.Println(errRes)
		res := <-respCh
		fmt.Println(res)
	}
}
```

Однако в таком цикле есть фатальная проблема - мы неминуемо попадём в deadlock, так как мы ожидаем отдельно сообщения сразу из обоих каналов. 

То есть мы: 

1. Сначала ожидаем сообщение из канала ошибки
2. Потом из канала успеха
3. Потом из канала ошибки. И второй ошибки уже нет. Мы остаёмся на этом канале и не выходим из него - то есть код не перейдёт к выполнению дальше. 

В такой записи нам нужно для резолва цикла получить 6 сообщений: по одному из каждого канала на каждую итерацию.  

```bash
> go run .

parse "h===ts://ya.ru": first path segment in URL cannot contain colon
200
fatal error: all goroutines are asleep - deadlock!
```

И нам нужна возможность собрать данные в один момент только из одного потока. Для этого нам нужен будет Select

### Select

Чтобы решить проблему, воспользуемся конструкцией `select`. Она позволяет дождаться готовности одной из операций с каналами. Если готовы сразу несколько, Go псевдослучайно выбирает одну из них.

Мы создали три горутины, поэтому у нас будет 3 ответных сообщения. Мы проходимся по списку ответов URL и на каждую итерацию мы будем брать по одному новому, первому прилетевшему сообщению из канала.  

`main.go`
```Go
func main() {  
    path := flag.String("file", "url.txt", "path to URL file")  
    flag.Parse()  
  
    file, err := os.ReadFile(*path)  
  
    if err != nil {  
       panic(err.Error())  
    }  
  
    urlSlice := strings.Split(string(file), "\n")  
    respCh := make(chan int)  
    errCh := make(chan error)  
  
    for _, url := range urlSlice {  
       go ping(url, respCh, errCh)  
    }  
  
	// коротка запись проходки по массиву, которая автоматически берёт длину
    for range urlSlice {  
	   // опеределяем switch на одну из операций
       select {  
       case err := <-errCh:  
          fmt.Println(err)  
       case res := <-respCh:  
          fmt.Println(res)  
       }  
    }  
}
```

Таким образом, мы обработаем сразу все сообщения из горутин

```bash
> go run .

parse "h===ts://ya.ru": first path segment in URL cannot contain colon
200
200
```

#### Как отключить одну ветку select

Допустим, вместо количества URL мы знаем только то, что отправители закроют оба канала. Как дочитать все ошибки, если канал с кодами мы уже закрыли?

```go
func printResults(codes <-chan int, errs <-chan error) {
	for codes != nil || errs != nil {
		select {
		case code, ok := <-codes:
			if !ok {
				codes = nil
				continue
			}
			fmt.Println(code)
		case err, ok := <-errs:
			if !ok {
				errs = nil
				continue
			}
			fmt.Println(err)
		}
	}
}
```

Закрытый и уже пустой канал всегда готов вернуть `0, false`. Если проигнорировать `ok`, то можем бесконечно выводить нули. А вот чтение и запись в `nil` канал блокируются навсегда. Поэтому присваиванием `nil` локальной переменной мы просто выключили эту ветку. Когда выключили обе - вышли из цикла.

Если ни одна операция не готова, `select` ждёт. Можно дописать `default`, тогда сразу попадём туда. В нашем цикле пустой `default` будет зря нагружать процессор. Ещё одну причину выйти из ожидания добавим в [[#Конвейер проверки ссылок]].


## Сеть

### TCP сервер

В нашем приложении для проверки ссылок мы уже пользовались `http.Get`. Теперь попробуем сами написать сервер. Начнём с одной операции будущего сокращателя ссылок. Передаём ему `go` и хотим получить обратно `https://go.dev`.

Для начала обойдёмся без HTTP. В пакете `net` можно работать с TCP, UDP и Unix-сокетами. Возьмём TCP. Как тут понять, что клиент уже передал нам весь хэш? Допустим, мы прочитали `g`. Это вся ссылка или следующим чтением придёт ещё и `o`?

В TCP мы получаем поток байтов. Два вызова `Write` могут попасть в один `Read` и наоборот. Договоримся с клиентом, что конец сообщения обозначаем через `\n`. На одно подключение будет один запрос.

`server / main.go`
```go
package main

import (
	"bufio"
	"fmt"
	"log"
	"net"
	"strings"
	"time"
)

var links = map[string]string{"go": "https://go.dev"}

func handle(conn net.Conn) error {
	defer conn.Close()
	if err := conn.SetDeadline(time.Now().Add(3 * time.Second)); err != nil {
		return err
	}

	reader := bufio.NewReaderSize(conn, 256)
	line, err := reader.ReadSlice('\n')
	if err != nil {
		return err
	}
	hash := strings.TrimSpace(string(line))
	address, ok := links[hash]
	if !ok {
		address = "NOT_FOUND"
	}
	_, err = fmt.Fprintln(conn, address)
	return err
}

func main() {
	listener, err := net.Listen("tcp", "127.0.0.1:4545")
	if err != nil {
		log.Print(err)
		return
	}
	defer listener.Close()

	for {
		conn, err := listener.Accept()
		if err != nil {
			log.Print(err)
			return
		}
		go func() {
			if err := handle(conn); err != nil {
				log.Print(err)
			}
		}()
	}
}
```

`Listen` вернул `net.Listener`, а `Accept` ждёт следующее подключение. Если при остановке мы сами закроем `listener`, то ожидающий `Accept` вернёт ошибку, которую можно распознать через `errors.Is(err, net.ErrClosed)`. Если вызвать `handle` синхронно, то один клиент может подключиться, ничего не отправить и задержать всех остальных. Поэтому каждое подключение передаём отдельной горутине. Закрываем его там же. Сама map пока доступна только на чтение.

`net.Conn` реализует уже знакомые нам `io.Reader` и `io.Writer`. Поэтому мы смогли передать его и в `bufio`, и в `fmt.Fprintln`. Если в 256 байт не поместилась строка с переводом строки, `ReadSlice` вернёт `bufio.ErrBufferFull`. Обрывок хэша искать не будем.

### TCP клиент

`client / main.go`
```go
package main

import (
	"bufio"
	"context"
	"errors"
	"fmt"
	"net"
	"os"
	"time"
)

func resolve(ctx context.Context, hash string) (string, error) {
	dialer := net.Dialer{Timeout: time.Second}
	conn, err := dialer.DialContext(ctx, "tcp", "127.0.0.1:4545")
	if err != nil {
		return "", err
	}
	defer conn.Close()
	if err := conn.SetDeadline(time.Now().Add(2 * time.Second)); err != nil {
		return "", err
	}
	if _, err := fmt.Fprintln(conn, hash); err != nil {
		return "", err
	}
	return bufio.NewReader(conn).ReadString('\n')
}

func main() {
	address, err := resolve(context.Background(), "go")
	if errors.Is(err, os.ErrDeadlineExceeded) {
		fmt.Println("Не дождались ответа")
		return
	}
	if err != nil {
		fmt.Println(err)
		return
	}
	fmt.Print(address)
}
```

В первом терминале выполним `go run ./server`, во втором - `go run ./client`. Увидим `https://go.dev`. Поменяем хэш и получим `NOT_FOUND`.

#### Таймаут подключения и чтения

А теперь заменим на клиенте `Fprintln` на `Fprint`. Ничего больше не меняем. Через две секунды получим «Не дождались ответа». Почему, если на подключение мы дали всего секунду?

Подключились мы сразу. Сервер ждёт от нас `\n`, а мы от него адрес. `DialContext` учитывает таймаут и отмену контекста при **подключении**. После этого отмена переданного контекста сама по себе уже не прервёт `Read` у нашего `conn`.

`SetDeadline` задаёт конкретный момент времени и для чтения, и для записи. Есть так же `SetReadDeadline` и `SetWriteDeadline`. Если хотим каждый раз давать клиенту три секунды на следующее сообщение, обновляем дедлайн перед чтением. Для проверки таймаута у сетевой ошибки можно использовать и `var e net.Error` вместе с `errors.As(err, &e) && e.Timeout()`.

#### Проверка без порта

Раз `handle` принимает `net.Conn`, зачем нам каждый раз поднимать сервер? `net.Pipe` вернёт два конца соединения в памяти. Заодно отправим хэш двумя частями.

`server / main_test.go`
```go
package main

import (
	"bufio"
	"fmt"
	"net"
	"testing"
)

func TestResolve(t *testing.T) {
	client, server := net.Pipe()
	defer client.Close()
	done := make(chan error, 1)
	go func() { done <- handle(server) }()

	for _, part := range []string{"g", "o\n"} {
		if _, err := fmt.Fprint(client, part); err != nil {
			t.Fatal(err)
		}
	}
	got, err := bufio.NewReader(client).ReadString('\n')
	if err != nil || got != "https://go.dev\n" {
		t.Fatalf("получили %q, ошибка %v", got, err)
	}
	if err := <-done; err != nil {
		t.Fatal(err)
	}
}
```

Выполним `go test ./server`. Тест проходит, хотя записей у нас две. Если бы мы передавали картинку, то внутри неё вполне мог встретиться байт `\n`. Тогда можно сначала передать размер фиксированным количеством байтов, проверить его до выделения памяти, а потом через `io.ReadFull` дочитать ровно столько байтов.

Для учебного сервера хватило одной горутины на подключение. В работающем сервисе ещё нужно ограничить число одновременных подключений и при остановке закрыть `listener` и дождаться обработчиков. А чтобы открыть короткую ссылку прямо из браузера, перейдём к HTTP. Разбор запроса и заголовков уже реализован в `net/http`.


## HTTP сервер

### Выбор HTTP сервера

Например, в NodeJS у нас достаточно скудный базовый инструментарий для создания своего API. Там мы должны строить огромный `switch-case` с роутами, методами под каждый роут и логикой выполнения операции под каждую разрезолвленную ветку. Поэтому, для упрощения разработки, люди берут fastify, express или NestJS.

В Go есть смежные варианты, которые можно выбрать, но базовый инструментарий, который предоставляет сама стандартная библиотека, крайне широк и самодостаточен.

Когда мы выбираем базу в качестве API сервера, нам нужно определиться с несколькими параметрами:

- Middleware
- Простой роутинг
- Передача контекста запроса
- Лёгкое логирование

Как таковая производительность от инструмента к инструменту - не меняется. Меняется интерфейс вызова команд, но каких-то крайних отличий нет. 

![](../../_png/Pasted%20image%2020260526211559.png)

| HttpRouter                                    | Frameworks                    |
| --------------------------------------------- | ----------------------------- |
| Встроен в стандартную библиотеку              | Сторонняя зависимость         |
| Часть функционала нужно будет написать руками | Много встроенного функционала |

### Простейший сервер

Создаём самый простой сервер на основе функционала пакета `net/http`: 

1. `ListenAndServe` - заставляет слушать приложение определённый порт на устройстве пользователя. Первым аргументом передаём адрес, а вторым кастомный ServeMux. Изначально используется глобальный ServeMux, который могут переопределять библиотеки, поэтому по-хорошему сюда нужно передать новый инстанс. 
2. `HandleFunc` - привязывает определённый обработчик к определённому пути сервера. 

Порядок в данном случае важен, так как мы сначала инициализируем все пути, а потом запускаем слушать эти роуты сервер. 

`main.go`
```Go
package main

import (
	"fmt"
	"net/http"
)

func hello(w http.ResponseWriter, req *http.Request) {
	fmt.Println("Hello")
}

func main() {
	http.HandleFunc("/hello", hello)
	fmt.Println("Server is listening on port 8081")
	http.ListenAndServe(":8081", nil)
}
```

Далее протестируем наш API любым инструментом (Bruno, Insomnia, Postman) и отправим GET запрос

![](../../_png/Pasted%20image%2020260526214040.png)

И в консоли после запуска выйдет сначала уведомление о том, что сервер запущен. После отправки запроса выйдет сообщение, которое выводит функция `hello()`.

```bash
> go run .

Server now listening on port 8081
Hello
```

### Как работают запросы

Общение с сервером в глобальном смысле делится на: 

1. Запрос данных
2. И ответ от сервера

Сервер, в свою очередь, является API 

![](../../_png/Pasted%20image%2020260527193146.png)

Когда мы отправляем запрос на определённый домен, он попадает в DNS, который ищет адрес конечной точки по этому домену в виде ip-адреса

![](../../_png/Pasted%20image%2020260527193648.png)

Далее у нас строится TCP туннель по найденному адресу

![](../../_png/Pasted%20image%2020260527193658.png)

И в рамках этого туннеля мы общаемся с сервером, отправляя и получая данные по протоколу HTTP с методом, путём, заголовками и телом запроса

![](../../_png/Pasted%20image%2020260527194118.png)

Сам TCP передаёт данные в рамках своего стрима с подтверждением доставки каждого чанка. 

![](../../_png/Pasted%20image%2020260527194250.png)

>[!info] Так же мы можем строить UDP соединение, которое работает быстрее, но не подтверждает полную отправку данных, что уплощает целостность отправленных данных.

### Свой ServerMux

Создаём свой инстанс сервера:

1. Создаём новый серверный роутер `NewServeMux`
2. Далее инстанциируем сам сервер `Server`
3. В конце остаётся только `server.ListenAndServe`, который запустит прослушивание порта по нашему кастомному серверу

`main.go`
```Go
package main  
  
import (  
    "fmt"  
    "net/http"
)  
  
func hello(resp http.ResponseWriter, req *http.Request) {  
    fmt.Println("Hello")  
}  
  
func main() {  
    router := http.NewServeMux()  
    router.HandleFunc("/hello", hello)  
  
    server := http.Server{  
       Addr:    ":8081",  
       Handler: router,  
    }  
  
    fmt.Println("Server now listening on port 8081")  
      
    server.ListenAndServe()  
}
```

```bash
> go run .

Server now listening on port 8081
Hello
```

### Методы и коды ответа



![](../../_png/Pasted%20image%2020260527202538.png)

Методы: 

- GET - Получить ресурс. Запросы с использованием этого метода могут только извлекать данные.
- HEAD - Запрашивает ресурс так же, как и метод GET, но без тела ответа.
- POST - Используется для отправки сущностей. Часто вызывает изменение состояния и эффекты.
- PUT - используется для отправки сущностей. Часто вызывает изменение состояния и эффекты.
- PATCH - используется для отправки сущностей. Часто вызывает изменение состояния и эффекты.
- DELETE - используется для отправки сущностей. Часто вызывает изменение состояния и эффекты.
- Connect - возвращает информацию по подключению
- Options - определяет возможные действия с определённым объектом
- Trace - отладка

Коды ответа: 

- 1хх - запрос продолжает обрабатываться
- 2хх - Успешный ответ: 200 - ОК, 201 - Created
- 3хх - Перенаправление: 301 - временное, 307 - постоянное
- 4хх - Ошибка клиента: 400 - bad request, 401 - unauthorized, 403 - forbidden, 404 - not found
- 5хх - Ошибка сервера: 500 - internal error, 502 - bad gateway, 503 - service unavailable

### Handler

Далее реализуем базовую структуру, которая будет отвечать за хранение всех хэндлеров сущности `Hello` в одном месте. Это будет наша входная точка, в которой будет находиться полный путь всех ручек определённой сущности.

Для начала создадим отдельный инстанс хэндлера: 

`handler.go`
```Go
package main

import (
	"fmt"
	"net/http"
)

// базовая структура сущности
type HelloHandler struct{}

// HOC для получения метода, который мы подвяжем к пути роутера
func (handler *HelloHandler) Hello() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println("Hello")
	}
}

// Основной инстанс для ручек, который принимает роутер и цепляет под него нужный функционал
func NewHelloHandler(router *http.ServeMux) {
	handler := &HelloHandler{}
	router.HandleFunc("/hello", handler.Hello())
}
```

И в главной функции нам только остаётся вызвать `NewHelloHandler`, который примет роутер

`main.go`
```Go
package main

import (
	"fmt"
	"net/http"
)

func main() {
	router := http.NewServeMux()
	
	// применяем хэндлер
	NewHelloHandler(router)

	server := http.Server{
		Addr:    ":8081",
		Handler: router,
	}

	fmt.Println("Server is listening on port 8081")
	server.ListenAndServe()
}
```

```bash
> go run .

Server now listening on port 8081
Hello
```



## Архитектура

### Обзор приложения

Сейчас мы будем вести разработку приложения для сокращения ссылок. 

Оно будет выполнять следующие задачи: 

1. Регистрация / вход для получения доступа к функционалу.
2. Создание ссылки: передаём длинную ссылку и возвращаем короткую.
3. Редирект при получении ссылки: когда мы переходим на наш домен с определённым id, то он берётся и возвращает клиенту редирект
4. Обработка статистики: сохранение информации по переходам

![](../../_png/Pasted%20image%2020260530090207.png)

Основных сущностей у нас будет 3: 

- User
	- register
	- login
- Link
	- create
	- goTo
	- get
- Stat: 
	- get

![](../../_png/Pasted%20image%2020260715201053.png)

### Структура приложения

Крайне важно для поддержания простой для других разработчиков и масштабируемой в рамках сервиса структуры - правильное формирование расположения блоков кода. 

Всего выделяют следующие модули: 

- `cmd` - основные приложения для текущего проекта
- `internal` - Внутренний код приложения и библиотек. Это код, который не должен использоваться в других приложениях и библиотеках.
- `pkg` - Код библиотек, пригодных для использования в сторонних приложениях
- `configs` - Шаблоны файлов конфигураций и файлы настроек по-умолчанию.
- `migrations` - миграции БД 
- `assets` - хранение статических ассетов
- `api` - описания API через openapi, надстройки и применения библиотек

Переносим всю логику нашего хэндлера методов сущности `Hello` в новый internal пакет по имени сущности - `hello`

`internal / hello / handler.go`
```Go
package hello
```

Затем нам нужно будет переместить `main.go` в `cmd` - это будет нашим единственным приложением. 

И далее в самом `main.go` импортируем модуль `hello` из его нового положения

`cmd / main.go`
```Go
package main

import (
	"ZeiZel/gomple/internal/hello"
	"fmt"
	"net/http"
)

func main() {
	router := http.NewServeMux()
	hello.NewHelloHandler(router)

	server := http.Server{
		Addr:    ":8081",
		Handler: router,
	}

	fmt.Println("Server is listening on port 8081")
	server.ListenAndServe()
}
```

С `internal` есть интересный момент. Если мы вынесем второе приложение в соседний репозиторий и попробуем импортировать оттуда наш `internal/hello`, то получим `use of internal package ... not allowed`. Импортировать этот пакет можно только из дерева, начинающегося с родительской папки `internal`. А вот `pkg` и `cmd` - просто договорённость об организации кода. Можно, например, отдельно запускать `go run ./cmd/api` и `go run ./cmd/migrate`, если в этих директориях лежат соответствующие пакеты `main`.

### Декомпозиция модуля

В приложении будет применяться Layered Architecture. 

Структура: 

- Handler - http обработчик запроса
- Service - дополнительный сервис с бизнес-логикой
- Repository - репозиторий доступа БД к сущности
- Payload (dto) - описание структур передаваемых и возвращаемых данных
- Errors - список errors для модуля

>[!info] Иногда, когда смысла не будет выносить хэндлер в сервис, мы будем напрямую из него обращаться в репозиторий.

![](../../_png/Pasted%20image%2020260530094026.png)

### Конфигурация

Зададим переменную окружения

`.env`
```
DSN=""
```

Далее реализуем модуль получения всех конфигураций

`configs / config.go`
```Go
package configs

import (
	"log"
	"os"

	"github.com/joho/godotenv"
)

// конфиг подключения к базе
type DbConfig struct {
	Dsn string
}

// общая конфигурация приложения
type Config struct {
	Db DbConfig
}

func LoadConfig() *Config {
	// получаем переменные окружения
	err := godotenv.Load()
	
	if err != nil {
		log.Println("Error loading .env file, using default config")
	}
	
	// формируем полную конфигурацию
	return &Config{
		Db: DbConfig{
			Dsn: os.Getenv("DSN"),
		},
	}
}
```

Далее просто подключаем конфигурацию в main точке входа

`cmd / main.go`
```Go
package main

import (
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/hello"
	"net/http"
)

func main() {
	conf := configs.LoadConfig()
	// ...
}
```

#### Модуль авторизация

Реализуем в модуле авторизации хэндлеры. 

Так как это POST запросы, то нужно прямо в строке с адресом пути к этим хэндлерам добавить в начале метод, по которому они будут вызываться. В нашем случае - POST. 

`internal / auth / handler.go`
```Go
package auth

import (
	"fmt"
	"net/http"
)

type AuthHandler struct{}

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println("Login")
	}
}

func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println("Register")
	}
}

func NewAuthHandler(router *http.ServeMux) {
	handler := &AuthHandler{}
	
	// Method Path
	router.HandleFunc("POST /auth/login", handler.Login())
	router.HandleFunc("POST /auth/register", handler.Register())
}
```

И далее подключим хэндлеры к роутеру в приложении

`cmd / main.go`
```Go
package main

import (
	"fmt"
	"ZeiZel/gomple/internal/auth"
	"net/http"
)

func main() {
	router := http.NewServeMux()
	auth.NewAuthHandler(router)

	server := http.Server{
		Addr:    ":8081",
		Handler: router,
	}

	fmt.Println("Server is listening on port 8081")
	server.ListenAndServe()
}
```

Если мы отправим GET на эти запросы, то получим в ответ стандартный 405. 

![](../../_png/Pasted%20image%2020260530095626.png)

Если мы отправим POST запрос, то получим правильный ответ

![](../../_png/Pasted%20image%2020260530095635.png)

```bash
> go run cmd/main.go 

Server now listening on port 8081
Login
Register
```

### Передача зависимостей

Далее нам нужно добавить базовую структуру передачи зависимостей в другие части приложения. Это нам нужно, чтобы шарить конфиг по приложению. 

Для начала добавим переменную `TOKEN` в окружение

`.env`
```
DSN=""
TOKEN="123"
```

Далее создадим отдельную структуру `AuthConfig`, которая будет хранить переменные, связанные с авторизацей. В данном случае, наш `TOKEN`

`configs/config.go`
```Go
package configs

import (
	"log"
	"os"

	"github.com/joho/godotenv"
)

type DbConfig struct {
	Dsn string
}

type AuthConfig struct {
	Secret string
}

type Config struct {
	Db   DbConfig
	Auth AuthConfig
}

func LoadConfig() *Config {
	err := godotenv.Load()
	if err != nil {
		log.Println("Error loading .env file, using default config")
	}
	return &Config{
		Db: DbConfig{
			Dsn: os.Getenv("DSN"),
		},
		Auth: AuthConfig{
			Secret: os.Getenv("TOKEN"),
		},
	}
}
```

Чтобы правильно передать зависимость в хэндлер, нужно:

1. создать отдельную структуру `AuthHandlerDeps`, которая будет представлять внешнее представление зависимостей для других компонентов 
2. и в `AuthHandler` указать структуру, которую мы будем хранить 
3. В данном случае внешний интерфейс и внутреннее представление будут одинаковыми

`internal / auth / handler.go`
```Go
package auth

import (
	"fmt"
	"ZeiZel/gomple/configs"
	"net/http"
)

// внешний интерфейс зависимостей
type AuthHandlerDeps struct {
	*configs.Config
}

// внутреннее представление зависимостей
type AuthHandler struct {
	*configs.Config
}

// добавляем поле deps
func NewAuthHandler(router *http.ServeMux, deps AuthHandlerDeps) {
	// инжектим зависимости
	handler := &AuthHandler{
		Config: deps.Config,
	}
	router.HandleFunc("POST /auth/login", handler.Login())
	router.HandleFunc("POST /auth/register", handler.Register())
}

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		// получаем зависимость
		fmt.Println(handler.Config.Auth.Secret)
		fmt.Println("Login")
	}
}

func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println("Register")
	}
}
```

И в `main` передаём зависимости

`cmd / main.go`
```Go
package main

import (
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/auth"
	"net/http"
)

func main() {
	// конфигурация
	conf := configs.LoadConfig()
	router := http.NewServeMux()
	// передача зависимостей из конфигурации
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config: conf,
	})

	server := http.Server{
		Addr:    ":8081",
		Handler: router,
	}

	fmt.Println("Server is listening on port 8081")
	server.ListenAndServe()
}
```

### Ответ от API

Нам нужно реализовать ответ нашего эндпоинта в формате JSON клиенту. 

Первое, что нам нужно сделать - это описать Payload наших данных; структуру ответа сервера. 

`internal / auth / payload.go`
```Go
package auth

type LoginResponse struct {
	Token string `json:"token"`
}
```

Далее доработаем ответ метода `Login`. За формирование response клиенту отвечает первый аргумент, который попадает к нам в функцию - `ResponseWriter`. Модифицируя его, мы обновляем данные, которые прилетят обратно клиенту. 

`internal/auth/handler.go`
```Go
package auth

import (
	"encoding/json"
	"fmt"
	"ZeiZel/gomple/configs"
	"net/http"
)

type AuthHandlerDeps struct {
	*configs.Config
}

type AuthHandler struct {
	*configs.Config
}

func NewAuthHandler(router *http.ServeMux, deps AuthHandlerDeps) {
	handler := &AuthHandler{
		Config: deps.Config,
	}
	router.HandleFunc("POST /auth/login", handler.Login())
	router.HandleFunc("POST /auth/register", handler.Register())
}

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println(handler.Config.Auth.Secret)
		fmt.Println("Login")
		
		// создаём структуру ответа
		res := LoginResponse{
			Token: "123",
		}
		// модифицируем заголовок и добавляем в него тип контента
		w.Header().Set("Content-Type", "application/json")
		// далее записываем статус ответа
		w.WriteHeader(201)
		// И биндим собранную структуру к response
		json.NewEncoder(w).Encode(res)
	}
}

func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		fmt.Println("Register")
	}
}
```

Теперь мы получаем от сервера ответ в формате JSON с нашим статус кодом и правильными заголовками

![](../../_png/Pasted%20image%2020260530112000.png)

![](../../_png/Pasted%20image%2020260530112029.png)

#### Пакет ответа

Для оптимизации записи ответа, куда удобнее будет использовать заранее подготовленную функцию, которая упростит задачу записи ответа. 

Реализуем в `pkg` отдельную shareable функцию для подготовки ответа - `Json`

`pkg / res / res.go`
```Go
package res

import (
	"encoding/json"
	"net/http"
)

func Json(w http.ResponseWriter, data any, statusCode int) {
	w.Header().Set("Content-Type", "application/json")
	w.WriteHeader(statusCode)
	json.NewEncoder(w).Encode(data)
}
```

И теперь просто применим её в нашем хэндлере

`internal / auth / handler.go`
```Go
package auth

import (
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/pkg/res"
	"net/http"
)

// ...

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		data := LoginResponse{
			Token: "123",
		}
		
		res.Json(w, data, http.StatusOK)
	}
}
```



## Запрос и валидация

### Чтение body

Сначала добавим структуру данных, которую будем ожидать от клиента

`internal / auth / payload.go`
```Go
package auth

type LoginRequest struct {
	Email    string `json:"email"`
	Password string `json:"password"`
}

type LoginResponse struct {
	Token string `json:"token"`
}
```

Далее нам нужно будет прочитать body с помощью `json.NewDecoder`, который декодирует тело и сохранит его в переменную отдельным методом `Decode`. 

`internal / auth / handler.go`
```Go
// ..
func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		
		var payload LoginRequest
		err := json.NewDecoder(req.Body).Decode(&payload)
		if err != nil {
			res.Json(w, err.Error(), 402)
		}
		fmt.Println(payload)
		
		data := LoginResponse{
			Token: "123",
		}
		res.Json(w, data, http.StatusOK)
	}
}
```

#### Простая валидация

Самая простая валидация будет выглядеть следующим образом: 

`internal / auth / handler.go`
```Go
func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		var payload LoginRequest
		
		err := json.NewDecoder(req.Body).Decode(&payload)
		
		// валидация тела через ветвления
		if err != nil {
			res.Json(w, err.Error(), 400)
			return
		}
		if payload.Email == "" {
			// возвращаем ошибку 
			res.Json(w, "Email required", 400)
			// прерываем выполнение функции
			return
		}
		if payload.Password == "" {
			res.Json(w, "Password required", 400)
			return
		}

		fmt.Println(payload)
		data := LoginResponse{
			Token: "123",
		}
		res.Json(w, data, http.StatusOK)
	}
}
```

Если отправим правильную структуру данных, то получим ответ

![](../../_png/Pasted%20image%2020260530204624.png)

В противном случае, получим ошибку

![](../../_png/Pasted%20image%2020260530204616.png)

>[!info] Однако это самый неэффективный метод валидации, так как большие структуры проверять таким образом будет крайне громоздко. 

### Regexp

Первый вариант валидации - через RegExp, которые можно найти в интернете. Для работы с ними, потребуется воспользоваться пакетом `regexp`, где мы сначала инстанциируем правило через `Compile`, а затем проверяем через `MatchString`. 

```Go
// запись через двойные кавычки с экранированием
regexp.Compile("[A-Za-z0-9\\._%+\\-]+@[A-Za-z0-9\\.\\-]+\\-[A-Za-z]{2,}")
// запись через косые кавычки без экранирования
reg, err := regexp.Compile(`[A-Za-z0-9\._%+\-]+@[A-Za-z0-9\.\-]+\. [A-Za-z]{2,}`)

if !reg.MatchString(payload.Email) {
	res.Json(w, "Wrong email", 400)
	return
}
```

Второй вариант - сразу проверят совпадение

```Go
match, err := regexp.MatchString(`[A-Za-z0-9\._%+\-]+@[A-Za-z0-9\.\-]+\. [A-Za-z]{2,}`, payload.Email)

if !match {
	res.Json(w, "Wrong email", 400)
	return
}
```

И третий, самый простой вариант, встроенная библиотека `mail`, которая возвращает спаршенный адрес

`internal / auth / handler.go`
```Go
func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		var payload LoginRequest
		err := json.NewDecoder(req.Body).Decode(&payload)
		if err != nil {
			res.Json(w, err.Error(), 402)
			return
		}
		if payload.Email == "" {
			res.Json(w, "Email required", 402)
			return
		}
		
		_, err = mail.ParseAddress(payload.Email)
		if err != nil {
			res.Json(w, "Wrong email", 402)
			return
		}
		
		if payload.Password == "" {
			res.Json(w, "Password required", 402)
			return
		}
		fmt.Println(payload)
		data := LoginResponse{
			Token: "123",
		}
		res.Json(w, data, http.StatusOK)
	}
}
```

### Go validator

Но, чтобы упростить валидацию, нам обязательно нужно воспользоваться специальным пакетом для валидации, который позволяет проверить значение по заданным нами правилам. 

Устанавливаем валидатор 

```bash
go get github.com/go-playground/validator/v10
```

Далее довешиваем теги `validate` для структур. Все возможные валидации нужно брать из документации валидатора. 

`internal/auth/payload.go`
```Go
package auth

type LoginRequest struct {
	Email    string `json:"email" validate:"required,email"`
	Password string `json:"password" validate:"required"`
}

type LoginResponse struct {
	Token string `json:"token"`
}
```

И в конце нам остаётся просто применить этот валидатор

`internal / auth / handler.go`
```Go
package auth

import (
	"encoding/json"
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/pkg/res"
	"net/http"

	"github.com/go-playground/validator/v10"
)

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, req *http.Request) {
		// Прочитать body
		var payload LoginRequest
		err := json.NewDecoder(req.Body).Decode(&payload)
		if err != nil {
			res.Json(w, err.Error(), 402)
			return
		}
		
		// инстанциируем валидатор
		validate := validator.New()
		// валидируем структуру
		err = validate.Struct(payload)
		// проверяем наличие ошибок
		if err != nil {
			res.Json(w, err.Error(), 402)
			return
		}
		
		fmt.Println(payload)
		data := LoginResponse{
			Token: "123",
		}
		res.Json(w, data, http.StatusOK)
	}
}
```

### Вынос обработчика

Каждый текущий хэндлер будет представлять собой серию из большого количества копирования кода. Чтобы не приходить к длинному спагетти-коду, стоит вынести повторяющийся функционал в отдельные функции-хэлперы в `pkg`. 

Какой функционал здесь выделяется: 

1. Декодирование body
2. Валидация body
3. Целиковая обработка body, которая будет включать в себя первые две функции и возврат 400 ошибки
4. Обработка response (уже реализовано)

Для начала, выделим функцию валидации body

`pkg / req / validate.go`
```Go
package req  
  
import (  
    "github.com/go-playground/validator/v10"  
)  
  
func IsValid[T any](payload T) error {  
    validate := validator.New()  
    err := validate.Struct(payload)  
    return err  
}
```

Далее декодируем тело запроса

`pkg / req / decode.go`
```Go
package req  
  
import (  
    "encoding/json"  
    "io"
)  
  
func Decode[T any](body io.ReadCloser) (T, error) {  
    var payload T  
    err := json.NewDecoder(body).Decode(&payload)  
  
    if err != nil {  
       return payload, err  
    }  
  
    return payload, nil  
}
```

И в конце объединим всё в одну функцию для обработки тела: декодирование -> проверка ошибки -> валидация -> проверка ошибки. 

`pkg / req / handle.go`
```Go
package req  
  
import (  
    "ZeiZel/go-adv/pkg/res"  
    "net/http"
)  
  
func HandleBody[T any](w *http.ResponseWriter, r *http.Request) (*T, error) {  
    body, err := Decode[T](r.Body)  
    if err != nil {  
       res.Json(*w, err.Error(), 400)  
       return nil, err  
    }  
  
    err = IsValid[T](body)  
    if err != nil {  
       res.Json(*w, err.Error(), 400)  
       return nil, err  
    }  
  
    return &body, nil  
}
```

В итоге, наш хэндлер упрощается до такой записи: 

`internal / auth / handler.go`
```Go
func (handler *AuthHandler) Login() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
       body, err := req.HandleBody[LoginRequest](&w, r)  
  
	   if err != nil {  
	      res.Json(w, err.Error(), 400)  
	   }
       fmt.Printf(body.Email, err)  
  
       response := LoginResponse{  
          Token: handler.Config.Auth.Token,  
       }  
       res.Json(w, response, http.StatusOK)  
    }  
}
```

#### Регистрация

Создадим отдельную структуру с данными для регистрации

`internal / auth / payload.go`
```Go
type RegisterRequest struct {
	Email    string `json:"email" validate:"required,email"`
	Password string `json:"password" validate:"required"`
	Name     string `json:"name" validate:"required"`
}

type RegisterResponse struct {
	Token string `json:"token"`
}
```

И далее применим для регистрации

`internal / auth / handler.go`
```Go
// ...
func (handler *AuthHandler) Register() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
       body, err := req.HandleBody[RegisterRequest](&w, r)  
       if err != nil {  
          return  
       }  
       fmt.Println(body)  
    }  
}
```

Если отправим неправильные данные, то получим ошибки

![](../../_png/Pasted%20image%2020260530225541.png)

А если отправим верные, то получим 200 без ошибок валидации

![](../../_png/Pasted%20image%2020260530225619.png)



## Подключение к БД

### Развёртывание PgSQL

Добавим композ с параметрами для запуска контейнера

`docker-compose.yml`
```YML
services:  
  postgres:  
    container_name: postgres_go  
    image: postgres:18.4  
    environment:  
      POSTGRES_USER: ${POSTGRES_USER:-postgres}  
      POSTGRES_PASSWORD: ${POSTGRES_PASSWORD:-my_pass}  
      PGDATA: /data/postgres  
    volumes:  
      - ./postgres-data:/data/postgres  
    ports:  
      - "5432:5432"
```

Далее уберём из отслеживания гитом volume контейнера с данными postgresql

`.gitignore`
```
/.env
/postgres-data
```

Далее запустим контейнер

```bash
docker compose up -d
```

### Подключение к базе

После того, как мы подняли базу в прошлом шаге, нужно к ней подключиться. Сделать это можно через внешний интерфейс PgSQL, через CLI утилиту или через расширения для IDE. 

В расширении передаём данные для подключения

![](../../_png/Pasted%20image%2020260530232901.png)

У нас появится база

![](../../_png/Pasted%20image%2020260530232907.png)

И далее создадим новый кастомный запрос для выполнения SQL кода

![](../../_png/Pasted%20image%2020260530233056.png)

Создадим БД `links`

```SQL
CREATE DATABASE links;
```

### Выбор ORM

ORM - это инструмент, который предоставляет нам Объектно-Ориентированное представление для работы с Базой Данных. 

Всего у нас на выбор есть 3 главных инструмента: 

- gorm - самая популярная и широкая по функционалу библиотека
- sqlx - миниатюрная библиотека для работы с SQL, в которой меньше функционала
- ent - аналог Entity Framework

### Подключение к GORM

Сначала составим нашу DSN строку для подключения к базе

`.env`
```bash
DSN="host=localhost user=postgres password=my_pass dbname=links port=5432 sslmode=disable"  
TOKEN=123
```

Дальше реализуем модуль для работы с базой данных. Тут мы сразу отключаем подключение к БД через интерфейс GORM

`pkg / db / db.go`
```Go
package db

import (
	"ZeiZel/gomple/configs"

	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

type Db struct {
	*gorm.DB
}

func NewDb(conf *configs.Config) *Db {
	// создаём инстанс db gorm и передаём туда драйвер postgres и конфиг gorm
	db, err := gorm.Open(postgres.Open(conf.Db.Dsn), &gorm.Config{})
	
	if err != nil {
		panic(err)
	}
	
	return &Db{db}
}
```

Дальше просто инстанциируем DB

`cmd / main.go`
```Go
import (
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/pkg/db"
	"net/http"
)

func main() {
	conf := configs.LoadConfig()
	_ = db.NewDb(conf)
	router := http.NewServeMux()
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config: conf,
	})
```

### Описание модели

Далее опишем модель для работы с ссылками. Она будет выполнять все основные CRUD операции для работы непосредственно с моделью данных сохраняемой ссылки. 

`internal / link / model.go`
```Go
package link  
  
import (  
    "math/rand"  
  
    "gorm.io/gorm"
)  
  
type Link struct {  
	// представление модели в gorm, которое хранит базовые поля любой сущности
    gorm.Model  
    Link string `json:"link"`  
    // поле хэша должно быть уникальным, поэтому это uniqueIndex
    Hash string `json:"hash" gorm:"uniqueIndex"`  
}  
  
// создания объекта по модели ссылки
func NewLink(url string) *Link {  
    return &Link{  
       Link: url,  
       Hash: randStringRunes(10),  
    }  
}  
  
var letterRunes = []rune("abcdefghijklmnoprstuvwxyzABCDEFGHIJKLMNOPRSTUVWZYZ")  

// генерация рандомного хэша  
func randStringRunes(n int) string {  
    b := make([]rune, n)  
      
    for i := range b {  
       b[i] = letterRunes[rand.Intn(len(letterRunes))]  
    }  
      
    return string(b)  
}
```

Сам функционал `gorm.Model` просто включает в себя базовые поля: id, дату создания, обновления и дату удаления (для мягкого удаления записей)

```Go
type Model struct {  
    ID        uint `gorm:"primarykey"`  
    CreatedAt time.Time  
    UpdatedAt time.Time  
    DeletedAt DeletedAt `gorm:"index"`  
}
```

### Автомиграции

Так же GORM предоставляет функционал автоматических миграций данных. 

Это удобно, когда мы хотим накатить новые модели данных на таблицы или обновить формат старых. 

`migrations / auto.go`
```Go
package main

import (
	"ZeiZel/gomple/internal/link"
	"os"

	"github.com/joho/godotenv"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func main() {
	err := godotenv.Load(".env")
	if err != nil {
		panic(err)
	}
	db, err := gorm.Open(postgres.Open(os.Getenv("DSN")), &gorm.Config{})
	if err != nil {
		panic(err)
	}
	// включение автоматической миграции
	db.AutoMigrate(&link.Link{})
}
```

Так как у нас появилось несколько входных точек, то будет куда удобнее воспользоваться Makefile, в котором мы сразу опишем команды для запуска отдельных приложений и скриптов

`Makefile`
```Makefile
run:  
    go run cmd/main.go  
  
migrate:  
    go run migrations/auto.go
```

Выполняем миграцию

```bash
make migrate
```

И теперь в нашей базе данных появилась таблица `links`, в которой находятся описанные нами поля

![](../../_png/Pasted%20image%2020260531161529.png)



## CRUD

#### Handler ссылок

Далее нужно разработать болванку под хэндлер ссылок, в которой будут находиться все операции над ссылками

`internal / link / handler.go`
```Go
package link  
  
import (  
    "ZeiZel/go-adv/configs"  
    "net/http"
)  
  
type LinkHandlerDeps struct {  
    *configs.Config  
}  
  
type LinkHandler struct {  
    *configs.Config  
}  
  
// инстанциируем роуты
func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {  
    handler := LinkHandler{  
       Config: deps.Config,  
    }  

	// кастомный путь, который назовём как hash
    router.HandleFunc("GET /{hash}", handler.GoTo())  
    router.HandleFunc("POST /link", handler.Create())  
    // из слага пути будем доставать id операции
    router.HandleFunc("PATCH /link/{id}", handler.Update())  
    router.HandleFunc("DELETE /link/{id}", handler.Delete())  
}  

// создаём ссылку
func (handler *LinkHandler) Create() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
    }  
}  
  
// обновляем ссылку
func (handler *LinkHandler) Update() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
    }  
}  
  
// удаляем ссылку
func (handler *LinkHandler) Delete() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
    }  
}  
  
// получаем основную ссылку и редиректимся
func (handler *LinkHandler) GoTo() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
    }  
}
```

И в конце просто применяем созданные хэндлеры к нашему роутеру

`cmd / main.go`
```Go
package main  
  
import (  
    "ZeiZel/go-adv/configs"  
    "ZeiZel/go-adv/internal/auth"    
    "ZeiZel/go-adv/internal/link"    
    "ZeiZel/go-adv/pkg/db"    
    "fmt"    
    "net/http"
)  
  
func main() {  
    conf := configs.LoadConfig()  
    _ = db.NewDb(conf)  
    router := http.NewServeMux()  
    auth.NewAuthHandler(router, auth.AuthHandlerDeps{  
       Config: conf,  
    })  
    link.NewLinkHandler(router, link.LinkHandlerDeps{  
       Config: conf,  
    })  
  
    server := http.Server{  
       Addr:    ":8081",  
       Handler: router,  
    }  
  
    fmt.Println("Server now listening on port 8081")  
  
    server.ListenAndServe()  
}
```

### Параметр запроса

Для получения переданного алиаса, нужно воспользоваться методом `PathValue` из `Request`

`internal / link / handler.go`
```Go
func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{}
	router.HandleFunc("POST /link", handler.Create())
	router.HandleFunc("PATCH /link/{id}", handler.Update())
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
}

func (handler *LinkHandler) Delete() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		id := r.PathValue("id")
		fmt.Println(id)
	}
}
```

### Паттерн репозитория

Репозиторий - это отдельная сущность на подобии хэндлера, которая выполняет операции над нашей базой данных. Никакие другие слои приложения не должны напрямую обращаться к БД, так как это не их зона ответственности. 

Первым делом, создадим репозиторий для сущности `link`, который имплементирует создание новой ссылки

`internal / link / repository.go`
```Go
package link

import "ZeiZel/go-adv/pkg/db"

type LinkRepository struct {
	Database *db.Db
}

func NewLinkRepository(database *db.Db) *LinkRepository {
	return &LinkRepository{
		Database: database,
	}
}

func (repo *LinkRepository) Create(link *Link) {

}
```

И далее добавим в зависимости хэндлера репозиторий ссылки

`internal / link / handler.go`
```Go
type LinkHandlerDeps struct {
	LinkRepository *LinkRepository
}

type LinkHandler struct {
	LinkRepository *LinkRepository
}

func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
	}

// ...

func (handler *LinkHandler) Create() http.HandlerFunc {  
    return func(w http.ResponseWriter, r *http.Request) {  
       handler.LinkRepository.Database.Create(Link{})  
    }  
}
```

А в головной функции останется инстанциировать репозиторий и передать его в хэндлер

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()

	// Repositories
	linkRepository := link.NewLinkRepository(db)

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config: conf,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
	})
```

### Создание ссылки

Сначала опишем принимаемый payload данных для сохранения ссылки

`internal / link / payload.go`
```Go
package link

type LinkCreateRequest struct {
	Url string `json:"url" validate:"required,url"`
}
```

Далее нам нужно в методе репозитория `Create` реализовать запись в БД значения через GORM. 

Чтобы записать данные в базу, нам достаточно просто вызвать метод `Create` самого GORM, который сам разрулит, в какую таблицу нужно занести данные благодаря тому, что в структуре `Link` мы передали `gorm.Model`. 

Всё, что содержит Model структуру, разруливается автоматом благодаря связи данных и БД. 

`internal / link / repository.go`
```Go
func (repo *LinkRepository) Create(link *Link) (*Link, error) {
	// можно указать конкретную таблицу, куда полетят данные
	// result := repo.Database.DB.Table("link").Create(link)
	// но из-за наличия gorm.Model - это не обязательно
	result := repo.Database.DB.Create(link)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return link, nil
}
```

Далее остаётся только имплементировать репозиторий

`internal / link / handler.go`
```Go
func (handler *LinkHandler) Create() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// парсим тело ответа
		body, err := req.HandleBody[LinkCreateRequest](&w, r)
		
		if err != nil {
			return
		}
		
		// создаём инстанс ссылки
		link := NewLink(body.Url)
		
		// записываем в базу ссылку через репозиторий
		createdLink, err := handler.LinkRepository.Create(link)
		
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		// отвечаем успешным респонсом создания
		res.Json(w, createdLink, http.StatusCreated)
	}
}
```

Когда отправляем запрос с неверной ссылкой, получаем ошибку валидации

![](../../_png/Pasted%20image%2020260603200825.png)

Когда отправляем правильную ссылку, получаем полную сохранённую структуру в базе данных

![](../../_png/Pasted%20image%2020260603200836.png)

И в базу все данные записываются

![](../../_png/Pasted%20image%2020260603201228.png)

### Получение ссылки

Сначала нам нужно получить ссылку по хэшу, который прилетел нам с клиента. Для реализации этого в GORM существует метод `First`, который принимает в себя:

1. Указатель на переменную, куда нужно сложить результат
2. Строку с SQL условиями, где в `?` подставляется строка, по которой ищем (можно вставлять сколько угодно `?`)
3. И сами значения, которые должны будут подставиться вместо `?` (передаём дальше через запятую, сколько нужно аргументов) 

`internal / link / repository.go`
```Go
func (repo *LinkRepository) GetByHash(hash string) (*Link, error) {
	var link Link
	result := repo.Database.DB.First(&link, "hash = ?", hash)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return &link, nil
}
```

В конце останется только имплементировать в хэндлере

`internal / link / handler.go`
```Go
func (handler *LinkHandler) GoTo() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// берём из пути слаг с именем хэш
		hash := r.PathValue("hash")
		
		link, err := handler.LinkRepository.GetByHash(hash)
		if err != nil {
			http.Error(w, err.Error(), http.StatusNotFound)
			return
		}
		
		// делаем редирект на найденную ссылку
		http.Redirect(w, r, link.Url, http.StatusTemporaryRedirect)
	}
}
```

В результате нам прилетит редирект на нужную ссылку

![](../../_png/Pasted%20image%2020260603203920.png)

#### Проверка hash

Далее нам нужно решить проблему повторяющегося хэша. Когда мы будем сохранять короткую ссылку, мы можем столкнуться с проблемой, что такой хэш уже существует. Поэтому нам нужно добавить возможность перегенерации хэша для ссылки. 

Первым делом, нужно вынести операцию генерации хэша в отдельную функцию. 

`internal / link / model.go`
```Go
func NewLink(url string) *Link {
	link := &Link{
		Url: url,
	}
	link.GenerateHash()
	return link
}

func (link *Link) GenerateHash() {
	link.Hash = RandStringRunes(6)
}
```

Далее нам нужно будет добавить в цикле проверку существования ссылки по определённому хэшу до записи созданной модели в базу

`internal / link / handler.go`
```Go
func (handler *LinkHandler) Create() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[LinkCreateRequest](&w, r)
		if err != nil {
			return
		}
		
		// создаём модель с новой ссылкой
		link := NewLink(body.Url)
		
		// проверяем существование ссылки по определённому хэшу
		for {
			existedLink, _ := handler.LinkRepository.GetByHash(link.Hash)
			if existedLink == nil {
				break
			}
			link.GenerateHash()
		}
		
		// и только теперь сохраняем модель в базу данных
		createdLink, err := handler.LinkRepository.Create(link)
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		res.Json(w, createdLink, http.StatusCreated)

	}
}
```

### Изменение ссылки

Добавим новую структуру `LinkUpdateRequest`, которая будет представлять собой тело запроса на изменение данных, куда мы передаём: hash для поиска и url, как новое значение ссылки

`internal / link / payload.go`
```Go
package link

type LinkCreateRequest struct {
	Url string `json:"url" validate:"required,url"`
}

type LinkUpdateRequest struct {
	Url  string `json:"url" validate:"required,url"`
	Hash string `json:"hash,omitempty"`
}
```

Далее нужно добавить метод `Update` в репозиторий, который с помощью `Updates` обновит определённую ссылку. Ссылка будет найдена с помощью данных по самой модели, которые автоматически создаёт GORM для модели. 
Метод `Clauses` здесь только добавляет возврат полной модели, а не только обновлённой её части. Его можно и выпустить, если нам не нужно никуда возвращать данные. 

`internal / link / repository.go`
```Go
import (  
    "ZeiZel/go-adv/pkg/db"  
    "errors"  
    "gorm.io/gorm"    
    "gorm.io/gorm/clause"
)

func (repo *LinkRepository) Update(link *Link) (*Link, error) {
	result := repo.Database.DB.
		// создание нового объекта 
		Clauses(clause.Returning{}).
		Updates(link)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return link, nil
}
```

В конце останется только добавить хэндлер для обновления ссылки

`internal / link / handler.go`
```Go
import (  
    "ZeiZel/go-adv/pkg/req"  
    "ZeiZel/go-adv/pkg/res"    
    "net/http"    
    "strconv"  
    "gorm.io/gorm"
)


func (handler *LinkHandler) Update() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[LinkUpdateRequest](&w, r)
		if err != nil {
			return
		}
		
		// получаем id ссылки
		idString := r.PathValue("id")
		// парсим id как число
		id, err := strconv.ParseUint(idString, 10, 32)
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		// создаём новую структуру ссылки и передаём в репозиторий для обновления
		link, err := handler.LinkRepository.Update(&Link{
			Model: gorm.Model{ID: uint(id)}, // переводим в uint
			Url:   body.Url,
			Hash:  body.Hash,
		})
		
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		res.Json(w, link, http.StatusCreated)
	}
}
```

И при отправке обновлённой ссылки, мы получили полностью новую обновлённую модель 

![](../../_png/Pasted%20image%2020260607175841.png)

### Удаление ссылки

Добавляем в репозиторий метод для очистки данных из текущего репозитория. Сигнатура метода `Delete` сначала принимает структуру, с которой мы работаем (определение таблицы) и в кратком формате можем передать `id` либо передать строку для поиска, как в методе `Update`

`internal / link / repository.go`
```Go
func (repository *LinkRepository) Delete(id uint) error {  
    result := repository.Database.DB.Delete(&Link{}, id)  
  
    if result.Error != nil {  
       return result.Error  
    }  
  
    return nil  
}
```

Далее добавим небольшой `Delete` хэндлер, который получит `id` и передаст его в репозиторий

`internal / link / handler.go`
```Go
func (handler *LinkHandler) Delete() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		idString := r.PathValue("id")
		id, err := strconv.ParseUint(idString, 10, 32)
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		err = handler.LinkRepository.Delete(uint(id))
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		
		res.Json(w, nil, 200)
	}
}
```

Далее отправим запрос на удаление

![](../../_png/Pasted%20image%2020260607181837.png)

И в базе у записи заполнилось поле deleted_at

![](../../_png/Pasted%20image%2020260607181925.png)

#### Проверка наличия

Далее нам нужно реализовать в репозитории поиск записи по id, чтобы сразу отбивать ошибкой DELETE запрос, если его не существует, так как дефолтно ответ всегда 200, даже при удалении несуществующей записи.  

Добавим метод `GetById`.

`internal / link / repository.go`
```Go
func (repo *LinkRepository) GetById(id uint) (*Link, error) {
	var link Link
	// ищем первое значение
	result := repo.Database.DB.First(&link, id)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return &link, nil
}
```

Далее нужно добавить проверку существования записи по определённому `id`

`internal / link / handler.go`
```Go
func (handler *LinkHandler) Delete() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		idString := r.PathValue("id")
		id, err := strconv.ParseUint(idString, 10, 32)
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		// проверяем существование записи по id
		_, err = handler.LinkRepository.GetById(uint(id))
		if err != nil {
			http.Error(w, err.Error(), http.StatusNotFound)
			return
		}
		
		err = handler.LinkRepository.Delete(uint(id))
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		
		res.Json(w, nil, 200)
	}
}
```

И теперь при отправке несуществующей записи, мы получим 404 вместо 200, которые летели раньше. 

![](../../_png/Pasted%20image%2020260607183756.png)



## Middleware

### Что такое middleware

Middleware - это подход, при котором мы реализовываем функцию-обработчик, что выполняет действие, преобразовывает или обогащает запрос

Сам запрос и другие элементы системы ничего не знают про этот обработчик. 

![](../../_png/Pasted%20image%2020260607184904.png)

| Плюсы                                      | Минусы                          |
| ------------------------------------------ | ------------------------------- |
| Удобство за счёт универсальной точки входа | Неявное преобразование запросов |

>[!success] В идеальном варианте, middleware должен минимально влиять на запрос. 

### Первый обработчик

Middleware в Go - это конструкция функции, которая возвращает другую функцию. 

Она принимает наш `http.Handler` и возвращает так же `http.Handler`. 

Поместим этот обработчик в `pkg` директорию, так как его можно переиспользовать и в другом проекте. 

`pkg / middleware / logs.go`
```Go
package middleware

import (
	"fmt"
	"net/http"
)

// принимает http.Handler и возвращает его же
func Logging(next http.Handler) http.Handler {
	// эта функция принимает функцию с сигнатурой функции http.HandlerFunc
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// выполняем логику до выполнения запроса
		fmt.Println("Logging")
		// триггерим обработку запроса
		next.ServeHTTP(w, r)
		// выполняем операцию после возвращения запроса
		fmt.Println("After")
	})
}
```

Применяем middleware. Обработчик оборачивает целиковый router. 

`cmd / main.go`
```Go
server := http.Server{
	Addr:    ":8081",
	// - Handler: router,
	Handler: middleware.Logging(router),
}

```

```bash
Logging
<Request>
After
```

### Wrapper Writer

Далее нам нужно реализовать расширенный Logging наших запросов, в который мы включим: время выполнения запроса, длительность выполнения, статус код, метод и путь

Сначала реализуем механизм обёртки `http.ResponseWriter`. Эта обёртка нам нужна будет, чтобы обернуть оригинальный запрос и достать из него `StatusCode` в middleware. 

В самой обёртке нам нужно будет только реализовать модифицированный `WriteHeader`, который будет выполнять оригинальный метод `WriteHeader` и выполнять нашу логику по сохранению в структуру `StatusCode`

`pkg / middleware / common.go`
```Go
package middleware

import "net/http"

// опишем через композицию интерфейс кастомного враппера
type WrapperWriter struct {
	http.ResponseWriter
	StatusCode int
}

// и далее переопределим WriteHeader, чтобы он так же заполнял внутреннее поле StatusCode при записи статуса
func (w *WrapperWriter) WriteHeader(statusCode int) {
	w.ResponseWriter.WriteHeader(statusCode)
	w.StatusCode = statusCode
}
```

И теперь нам нужно имплементировать `WrapperWriter` и время выполнения запроса через `time`. 

Так же тут мы используем `log` библиотеку, которая сразу даст дату и время вывода лога. 

`pkg / middleware / logs.go`
```Go
package middleware

import (
	"log"
	"net/http"
	"time"
)

func Logging(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// время начала запроса
		start := time.Now()
		// оборачиваем запрос в обёртку
		wrapper := &WrapperWriter{
			ResponseWriter: w,
			// и сразу прокидываем 200 статус код
			StatusCode:     http.StatusOK,
		}
		// пердаём в запрос модифицированный Writer
		next.ServeHTTP(wrapper, r)
		// логируем данные по запросу
		log.Println(
			wrapper.StatusCode, 
			r.Method, 
			r.URL.Path, 
			// время, которое прошло с переданного (start)
			time.Since(start)
		)
	})
}
```

```bash
2024/09/12 11:13:23 201 PATCH /Link/3 34.449958ms
```

### CORS

Далее добавим ещё один middleware, который будет у нас отвечать за реализацию CORS

CORS - это функционал ограничения общения между разными доменами

Конкретно в данном случае CORS будет разрешать принимать запросы с любого домена. Но в реальной разработке нужно подкладывать список доступных доменов, с которых мы сможем получать запросы. 

`pkg / middleware / cors.go`
```Go
package middleware

import "net/http"

// CORS middleware
func CORS(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// берём Origin из запроса
		origin := r.Header.Get("Origin")
		
		// если его нет, то просто выполянем запрос
		if origin == "" {
			next.ServeHTTP(w, r)
			return
		}
		
		// обновляем заголовок нашего ответа
		header := w.Header()
		header.Set("Access-Control-Allow-Origin", origin) // разрешаем текущий origin
		header.Set("Access-Control-Allow-Credentials", "true") // разрешаем CORS

		// если у нас браузер отправляет метод OPTIONS, то будет правильно вернуть ему список доступных методов и заголовков
		if r.Method == http.MethodOptions {
			header.Set("Access-Control-Allow-Methods", "GET,PUT,POST,DELETE,HEAD,PATCH")
			header.Set("Access-Control-Allow-Headers", "authorization,content-type,content-length")
			header.Set("Access-Control-Max-Age", "86400")
			return
		}
		
		// и теперь можем приступить к выполнению запроса
		next.ServeHTTP(w, r)
	})
}
```

Далее для применения ещё одного middleware, нам достаточно будет обернуть его в другой

`cmd/main.go`
```Go
server := http.Server{
	Addr:    ":8081",
	// - Handler: middleware.Logging(router),
	Handler: middleware.CORS(middleware.Logging(router)),
}
```

### Stack middleware

Посредников у нас может быть большое количество, поэтому нам нужно будет научить стакать все Middlewares

Реализуем функцию Chain, которая будет оборачивать в себя каждый middleware

`pkg / middleware / chain.go`
```Go
package middleware

import "net/http"

// тип middleware
type Middleware func(http.Handler) http.Handler

func Chain(middlewares ...Middleware) Middleware {
	// возвращаем middleware
	return func(next http.Handler) http.Handler {
		// проходимся по всем middleware
		for i := len(middlewares) - 1; i >= 0; i-- {
			// оборачиваем каждый друг в друга
			next = middlewares[i](next)
		}
		
		// возвращаем итоговый стек middleware
		return next
	}
}
```

Теперь остаётся только применить новый stack middleware 

`cmd / main.go`
```Go
// Middlewares - стакаем все middleware
stack := middleware.Chain(
	middleware.CORS,
	middleware.Logging,
)

server := http.Server{
	Addr:    ":8081",
	// - Handler: middleware.CORS(middleware.Logging(router)),
	Handler: stack(router), // применяем stack middlewares
}
```

#### Получение bearer

Далее нужно будет реализовать функцию для вытаскивания Bearer токена из заголовка запроса. 

`pkg / middleware / auth.go`
```Go
package middleware

import (
	"fmt"
	"net/http"
	"strings"
)

func IsAuthed(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// проверяем наличие заголовка
		authedHeader := r.Header.Get("Authorization")
		// убираем базовую часть с Bearer, чтобы достать только токен
		token := strings.TrimPrefix(authedHeader, "Bearer ")
		fmt.Println(token)
		next.ServeHTTP(w, r)
	})
}
```

Далее применяем заголовок ко всему стеку

`cmd / main.go`
```Go
stack := middleware.Chain(
	middleware.CORS,
	middleware.Logging,
	middleware.IsAuthed,
)
```

Теперь у нас происходит проверка авторизации на всех запросах

```bash
> go run cmd/main.go

Server is listening on port 8081
LDJKJSLD
2024/09/13 16:15:27 201 PATCH /Link/3 7.952583ms
```

### Middleware для роутеров

Проверять токен на всех роутах не очень нужно, так как часть наших запросов будет оставаться публичной. По-сути GET должен оставаться public, чтобы каждый мог переходить по ссылке. 

Поэтому уберём проверку авторизации из stack. 

`cmd / main.go`
```Go
stack := middleware.Chain(
	middleware.CORS,
	middleware.Logging,
)
```

А потом применим этот middleware только для одного роута и заменим тут `HandleFunc` на `Handle`, так как сигнатура вызова тоже поменяется

`internal / link / handler.go`
```Go
func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
	}
	router.HandleFunc("POST /link", handler.Create())
	// оборачиваем пока только один роут в Guard
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update()))
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
}
```



## Авторизация

### Что такое JWT

JWT - JSON Web Token - это стандарт авторизации через токены JSON, которые возвращает сервер. По токенам происходит подтверждение статуса авторизации пользователя. 

Последовательность работы: 

1. Клиент отправляет данные для авторизации
2. В случае успешной авторизации клиент получает обратно JWT (token)
3. При отправке запроса, который требует авторизацию, пользователь отправляет заголовок вида `Authorization: Bearer {{token}}`, который будет проверен на сервере. 
4. Сервер проверяет токен по хранимому на его стороне секрету и декодирует этот токен. 
5. Затем проверенный запрос выполняется на сервере. 

>[!attention] Но проблема этой схемы заключается в том, что тут токен не ограничен по времени. Если злоумышленник сворует данные токена, то сможет пользоваться им, чтобы выполнять действия от лица пользователя. 

![](../../_png/Pasted%20image%2020260709084756.png)

Поэтому есть более продвинутая версия с токеном, который ограничен по времени, но обновляется за счёт refresh token. 

Как у нас работает эта логика: 

1. Пользователь обратно на запрос авторизации получает `token` и `refresh token`. 
2. По этому `refresh token` пользователь получает новые `token` и `refresh token`. 

![](../../_png/Pasted%20image%2020260709084920.png)

#### Модель пользователя

Нужно реализовать модель пользователя, в которой мы опишем поля для авторизации. Этого будет достаточно в рамках маленького проекта, но в рамках большого стоит вынести данные авторизации отдельно от пользователя. 

Создадим отдельный модуль `user` и в рамках него опишем модель

`internal / user / model.go`
```Go
package user

import "gorm.io/gorm"

type User struct {
	gorm.Model
	Email    string `gorm:"index"` // это поле будет являться индексом для быстрого поиска
	Password string
	Name     string
}
```

Далее нужно будет обновить автомиграцию и добавить туда новую модель пользователя

`migrations / auto.go`
```Go
func main() {
	err := godotenv.Load(".env")
	if err != nil {
		panic(err)
	}
	db, err := gorm.Open(postgres.Open(os.Getenv("DSN")), &gorm.Config{})
	if err != nil {
		panic(err)
	}
	
	db.AutoMigrate(
		&link.Link{}, 
		// передаём указатель на пользователя 
		&user.User{},
	)
}
```

```bash
go run migration/auto.go
```

#### Репозиторий пользователей

Далее нужно реализовать репозиторий пользователя, в рамках которого нам нужно будет создавать пользователя и находить его по Email

`internal / user / repository.go`
```Go
package user

import "ZeiZel/gomple/pkg/db"

// создадим структуру репозитория пользователя
type UserRepository struct {
	database *db.Db
}

// инстанс репозитория пользователя
func NewUserRepository(database *db.Db) *UserRepository {
	return &UserRepository{database: database}
}

// создание пользователя
func (repo *UserRepository) Create(user *User) (*User, error) {
	result := repo.database.DB.Create(user)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return user, nil
}

// поиск пользователя по почте
func (repo *UserRepository) FindByEmail(email string) (*User, error) {
	var user User
	
	result := repo.database.DB.First(&user, "email = ?", email)
	
	if result.Error != nil {
		return nil, result.Error
	}
	
	return &user, nil
}
```

### Сервис авторизации

Дальше нужно реализовать сервис авторизации пока без шифрования пароля. 

Сервис - это сущность, которая хранит бизнес-логику. В нашем процессе авторизации потребуется реализовать Сервис, так как логики будет достаточно. 

Для начала добавим константу сообщения о том, что наш пользователь уже существует. 

`internal / auth / errors.go`
```Go
package auth

const (
	ErrUserExists = "user exists"
)
```

Далее приступим к реализации сервиса авторизации. Тут мы будем манипулировать как раз репозиторием пользователя.  

`internal / auth / service.go`
```Go
package auth

import (
	"errors"
	"ZeiZel/gomple/internal/user"
)

// структура сервиса авторизации, которая принимает репозиторий в DI
type AuthService struct {
	UserRepository *user.UserRepository
}

// Конструктор сервиса авторизации
func NewAuthService(userRepository *user.UserRepository) *AuthService {
	return &AuthService{UserRepository: userRepository}
}

// Метод регистрации пользователя
func (service *AuthService) Register(email, password, name string) (string, error) {
	// ищем пользователя по email - его не должно существовать в системе
	existedUser, _ := service.UserRepository.FindByEmail(email)
	
	// если он есть, то выбрасываем ошибку
	if existedUser != nil {
		return "", errors.New(ErrUserExists)
	}
	
	// создаём пользователя пока без пароля
	user := &user.User{
		Email:    email,
		Password: "",
		Name:     name,
	}
	
	// создаём этого пользователя через репозиторий
	_, err := service.UserRepository.Create(user)
	
	if err != nil {
		return "", err
	}
	
	return user.Email, nil
}
```

Далее опишем ручку регистрации в хэндлере авторизации. В неё нам теперь нужно просто добавить вызов метода `Register` из `AuthService`

`internal / auth / handler.go`
```Go
// передача зависимости AuthService
type AuthHandlerDeps struct {
	*configs.Config
	*AuthService
}

// передача зависимости AuthService
type AuthHandler struct {
	*configs.Config
	*AuthService
}

func NewAuthHandler(router *http.ServeMux, deps AuthHandlerDeps) {
	handler := &AuthHandler{
		Config:      deps.Config,
		// передача зависимости AuthService
		AuthService: deps.AuthService,
	}
	router.HandleFunc("POST /auth/login", handler.Login())
	router.HandleFunc("POST /auth/register", handler.Register())
}

// регистрация
func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[RegisterRequest](&w, r)
		
		if err != nil {
			return
		}
		
		// имплементируем вызов
		handler.AuthService.Register(body.Email, body.Password, body.Name)
	}
}
```

И в конце нам остаётся только добавить новый `authService` и передать в него `userRepository` для работы с пользователем. 

Потом подключаем `NewAuthHandler`, который докинет новые роуты

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()

	// Repositories
	linkRepository := link.NewLinkRepository(db)
	userRepository := user.NewUserRepository(db) // создаём репозиторий пользователя 

	// Services
	authService := auth.NewAuthService(userRepository)

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
```

### Bcrypt

Сначала установим зависимость, которая позволит нам шифровать полученные пароли. 

```bash
go get -u golang.org/x/crypto/bcrypt
```

Далее имплементируем шифрование пароля пользователя через библиотеку `bcrypt`. С помощью метода `GenerateFromPassword`

`internal / auth / service.go`
```Go
import (
	"errors"
	"ZeiZel/gomple/internal/user"

	"golang.org/x/crypto/bcrypt"
)

func (service *AuthService) Register(email, password, name string) (string, error) {
	existedUser, _ := service.UserRepository.FindByEmail(email)
	
	if existedUser != nil {
		return "", errors.New(ErrUserExists)
	}
	
	// генерируем закодированный пароль из brypt
	hashedPassword, err := bcrypt.GenerateFromPassword(
		[]byte(password), 
		// так же передаём степень 2^x раундов шифрования
		// MinCost = 4, DefaultCost = 10, MaxCost = 31
		bcrypt.DefaultCost,
	)
	
	if err != nil {
		return "", err
	}
	user := &user.User{
		Email:    email,
		// а сюда передаём массив байт сгенерированного шифра в виде строки
		Password: string(hashedPassword),
		Name:     name,
	}
	
	_, err = service.UserRepository.Create(user)
	
	if err != nil {
		return "", err
	}
	
	return user.Email, nil
}
```

#### Логин пользователя

Далее нужно реализовать логин пользователя в систему. 

Сначала предусмотрим ошибку, что пользователь ввёл неверные пароль или почту 

`internal / auth / errors.go`
```Go
package auth

const (
	ErrUserExists      = "user exists"
	ErrWrongCredetials = "wrong email or password"
)
```

Дальше реализуем сервис по логину пользователя. 

Тут уже нам нужно: 

1. Сначала найти пользователя по почте через метод репозитория
2. Далее нужно будет сравнить собранный зашифрованный пароль и тот, что сохранён в базе через `CompareHashAndPassword`

`internal / auth / service.go`
```Go
func (service *AuthService) Login(email, password string) (string, error) {
	// проверяем, существует ли пользователь
	existedUser, _ := service.UserRepository.FindByEmail(email)
	
	// кидаем ошибку, если нет
	if existedUser == nil {
		return "", errors.New(ErrWrongCredetials)
	}
	
	// далее сверяем, что пароль пользователя собирается ровно в такой же шифрованный массив байт
	err := bcrypt.CompareHashAndPassword([]byte(existedUser.Password), []byte(password))
	
	if err != nil {
		return "", errors.New(ErrWrongCredetials)
	}
	
	return existedUser.Email, nil
}
```

Далее нам остаётся только доработать хэндлер авторизации и вызвать там `Login` из `AuthService`. 

Пока мы фейково будем возвращать при успехе токен Bearer

`internal / auth / handler.go`
```Go
func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[LoginRequest](&w, r)
		if err != nil {
			return
		}
		
		// проверяем авторизацию пользователя
		email, err := handler.AuthService.Login(body.Email, body.Password)
		
		fmt.Println(email, err)
		
		// собираем фейковый токен
		data := LoginResponse{
			Token: "123",
		}
		
		res.Json(w, data, http.StatusOK)
	}
}
```

### Создание JWT

Далее нам нужно перейти к реализации создания JWT

Установим библиотеку jwt-go, которая позволит легко орудовать JWT. 

```bash
go get github.com/golang-jwt/jwt/v5 
```

Далее добавим новый пакейдж, который будет собирать JWT

`pkg / jwt / jwt.go`
```Go
package jwt

import "github.com/golang-jwt/jwt/v5"

type JWT struct {
	Secret string
}

func NewJWT(secret string) *JWT {
	return &JWT{
		Secret: secret,
	}
}

func (j *JWT) Create(email string) (string, error) {
	t := jwt.NewWithClaims(
		// выбираем метод генерации JWT
		jwt.SigningMethodHS256, 
		// далее собираем payload, который будем сохранять в JWT
		jwt.MapClaims{
			"email": email,
		},
	)
	
	// Далее собираем подписанную строку нашим секретом
	s, err := t.SignedString([]byte(j.Secret))
	
	if err != nil {
		return "", err
	}
	
	return s, nil
}
```

#### Финал авторизации

Добавим SHA256 секрет для генерации JWT

`.env`
```env
DSN=...
SECRET="/2+ХnmJGz1jЗehIVI/5P9kl+CghrEЗDcS7rnT+qar5w="
```

Потом добавим в конфигурацию загрузку секрета

`configs / config.go`
```Go
func LoadConfig() *Config {
	err := godotenv.Load()
	
	if err != nil {
		log.Println("Error loading .env file, using default config")
	}
	
	return &Config{
		Db: DbConfig{
			Dsn: os.Getenv("DSN"),
		},
		Auth: AuthConfig{
			Secret: os.Getenv("SECRET"),
		},
	}
}
```

Потом нам остаётся имплементировать вызов нашего JWT в функициях регистрации и авторизации. 
Логика генерации токена и возвращения его пользователю будет абсолютно одинаковыми, поэтому выглядеть будут идентично. 

`internal / auth / handler.go`
```Go
package auth

import (
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/pkg/jwt"
	"ZeiZel/gomple/pkg/req"
	"ZeiZel/gomple/pkg/res"
	"net/http"
)

type AuthHandlerDeps struct {
	*configs.Config
	*AuthService
}

type AuthHandler struct {
	*configs.Config
	*AuthService
}

func NewAuthHandler(router *http.ServeMux, deps AuthHandlerDeps) {
	handler := &AuthHandler{
		Config:      deps.Config,
		AuthService: deps.AuthService,
	}
	router.HandleFunc("POST /auth/login", handler.Login())
	router.HandleFunc("POST /auth/register", handler.Register())
}

func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[LoginRequest](&w, r)
		if err != nil {
			return
		}
		
		// проверяем авторизацию пользователя
		email, err := handler.AuthService.Login(body.Email, body.Password)
		// если получили ошибку
		if err != nil {
			// то возвращаем ошибку http, что пользователь не авторизован
			http.Error(w, err.Error(), http.StatusUnauthorized)
			return
		}
		
		// генерируем JWT по почте с секретом из конфигуратора
		token, err := jwt.NewJWT(handler.Config.Auth.Secret).Create(email)
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		
		// и теперь в теле мы можем вернуть настоящий JWT
		data := LoginResponse{
			Token: token,
		}
		
		res.Json(w, data, http.StatusOK)
	}
}

func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[RegisterRequest](&w, r)
		if err != nil {
			return
		}
		
		email, err := handler.AuthService.Register(body.Email, body.Password, body.Name)
		if err != nil {
			http.Error(w, err.Error(), http.StatusUnauthorized)
			return
		}
		
		token, err := jwt.NewJWT(handler.Config.Auth.Secret).Create(email)
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		
		data := RegisterResponse{
			Token: token,
		}
		
		res.Json(w, data, http.StatusCreated)
	}
}
```



## Контекст

### Что такое контекст

Контекст - это встроенный пакет стандартной библиотеки Go, который предоставляет набор инструментов для управления параллельными операциями и передачей данных. 

>[!info] Это инструмент, который плотно взаимодействует с горутинами. 

Возможности: 

- Передача key/value
- Сигналы отмены
- Deadlines

Но самое главное заключается в том, что Context встроен в роутер и можно в любой момент получить данные по предыдущим обработчикам в этом контексте из request. 

```Go
func HelloHandler(w http.ResponseWriter, req *http.Request) {
	req.Context()
}
```

### WithTimeout

Инициализация пустого контекста происходит через вызов `context.Background`. Она создаёт контекст без таймеров, значений и дедлайнов. 

Потом нам нужно в этот контекст положить какую-либо функциональность. Для этого мы воспользуемся методом `WithTimeout`, который положит в контекст конкретный таймаут для горутин. 

Чтобы достать факт того, что таймаут в контексте уже вышел, нам нужно будет вызвать `ctxWithTimeout.Done()`

`cmd / main.go`
```Go
package main

import (
	"context"
	"fmt"
	"time"
)

func main() {
	// создание пустого контекста, который потом можно будет преобразовать
	ctx := context.Background()
	// далее создаём таймер внутри нашего контекста ctx
	ctxWithTimeout, cancel := context.WithTimeout(ctx, 2*time.Second)
	// закрываем контекст в самом конце выполнения стека
	defer cancel()

	done := make(chan struct{})
	go func() {
		time.Sleep(3 * time.Second)
		close(done)
	}()

	select {
	// если горутина выполнила операцию, то выполним следующую операцию
	case <-done:
		fmt.Println("Succeed")
	// если контекст отвалился по таймауту, то свалимся в этот кейс
	case <-ctxWithTimeout.Done():
		fmt.Println("Timeout")
	}
}
```

### WithValue

Далее переходим к `WithValue`, который позволяет подвязать определённые данные под контекст. 

Сразу нужно обратить внимание на две вещи: 

1. Значения из `ctxWithValue.Value` (используется для получения значения) возвращаются в `any` типе и их нужно кастовать. 
2. Тут мы сразу в условии описали присвоение значения и проверку условия через `;`

`cmd / main.go`
```Go
func main() {
	// создаём отдельный тип для ключа контекста, чтобы избежать коллизий
	type key int
	const EmailKey key = 0
	// создаём контекст
	ctx := context.Background()
	// присваиваем в контекст значение
	ctxWithValue := context.WithValue(ctx, EmailKey, "asdasd@mail.ru")

	// получаем из контекста данные и кастуем из any к строке, а потом проверяем, что значение кастанулось корректно
	if userEmail, ok := ctxWithValue.Value(EmailKey).(string); ok {
		fmt.Println(userEmail)
	} else {
		fmt.Println("Not email")
	}
}
```

### WithCancel

Метод `WithCancel` принимает в себя контекст и возвращает метод `cancel` вторым аргументом. Он позволяет нам отправить сигнал `Done`, под который подвяжется горутина и остановит своё выполнение. 

`cmd / main.go`
```Go
func tickOperation(ctx context.Context) {
	// создадим норвый тикер, который вернёт канал
	// из канала мы будем брать тики раз в 200мс
	ticker := time.NewTicker(200 * time.Millisecond)

	for {
		select {
		// собираем тик из канала
		case <-ticker.C:
			fmt.Println("Tick")
		// собираем ивент отмены по контексту
		case <-ctx.Done():
			fmt.Println("Done")
			return
		}
	}
}

func main() {
	// создаём контекст с отменой
	ctxWithCancel, cancel := context.WithCancel(context.Background())

	// стартуем операции с тиками
	go tickOperation(ctxWithCancel)

	time.Sleep(2000 * time.Millisecond)

	// выполняем отмену
	cancel()

	time.Sleep(2000 * time.Millisecond)
}
```

```bash
Tick
Tick
Tick
Tick
Tick
Tick
Tick
Tick
Tick
Tick
Done
```

### Конвейер проверки ссылок

Вернёмся к [[#Select|проверке URL]]. Что, если нам из файла нужна только первая рабочая ссылка? Сделаем `return` прямо в момент получения первого 200. Куда теперь остальные горутины будут отправлять свои результаты?

В консольном приложении при выходе из `main` мы этого даже не заметим. А в хэндлере сокращателя ссылок выйдем только из одного запроса. При каждом следующем вызове будем оставлять ещё несколько висящих горутин.

Давайте заодно решим вторую проблему. Если нам передали 10000 адресов, мы не хотим одновременно делать 10000 запросов. Разобьём работу на три части.

1. Первая горутина отдаёт адреса по одному.
2. Три горутины разбирают адреса из общего канала и проверяют их.
3. В хэндлере читаем результаты и забираем первый подходящий.

`internal / link / check.go`
```go
package link

import (
	"context"
	"errors"
	"net/http"
	"strings"
	"sync"
)

func addresses(ctx context.Context, urls []string) <-chan string {
	out := make(chan string)
	go func() {
		defer close(out)
		for _, raw := range urls {
			address := strings.TrimSpace(raw)
			if address == "" {
				continue
			}
			select {
			case out <- address:
			case <-ctx.Done():
				return
			}
		}
	}()
	return out
}
```

Пока мы ещё ничего не проверяли. Только подготовили вход. Если все три обработчика заняты, то отправитель подождёт на `out <- address`. Но если отменим запрос, он сможет выйти через вторую ветку.

В этом же файле добавим саму проверку. Для примера берём заранее известные нам адреса наших сервисов.

```go
func available(ctx context.Context, client *http.Client, address string) bool {
	req, err := http.NewRequestWithContext(ctx, http.MethodGet, address, nil)
	if err != nil {
		return false
	}
	resp, err := client.Do(req)
	if err != nil {
		return false
	}
	defer resp.Body.Close()
	return resp.StatusCode == http.StatusOK
}

func check(ctx context.Context, client *http.Client, in <-chan string) <-chan string {
	out := make(chan string)
	var wg sync.WaitGroup
	for range 3 {
		wg.Go(func() {
			for {
				select {
				case <-ctx.Done():
					return
				case address, ok := <-in:
					if !ok {
						return
					}
					if !available(ctx, client, address) {
						continue
					}
					select {
					case out <- address:
					case <-ctx.Done():
						return
					}
				}
			}
		})
	}
	go func() {
		wg.Wait()
		close(out)
	}()
	return out
}
```

Почему `close(out)` вынесли в четвёртую горутину? Если каждый обработчик закроет канал после своего последнего URL, другой в этот момент ещё может отправлять результат. А если сразу вызвать `wg.Wait()` в `check`, то до `return out` мы не дойдём, пока кто-нибудь не прочитает первый успешный результат. Читать его пока некому.

```go
func FirstAvailable(parent context.Context, client *http.Client, urls []string) (string, error) {
	ctx, cancel := context.WithCancel(parent)
	defer cancel()

	in := addresses(ctx, urls)
	for address := range check(ctx, client, in) {
		return address, nil
	}
	if err := ctx.Err(); err != nil {
		return "", err
	}
	return "", errors.New("нет доступных ссылок")
}
```

Теперь в хэндлере можем вызвать `FirstAvailable(r.Context(), client, urls)`. Клиенту зададим `Timeout`, как в [[#Свой http.Client]]. Нашли первый ответ - срабатывает `defer cancel()`. Отмену увидят и отправитель, и обработчики, и уже запущенные HTTP запросы. Если пользователь закрыл соединение раньше, то отмена придёт через родительский контекст. Поэтому `ctx` передаём первым аргументом по цепочке вызовов. Хранить контекст одного запроса в общей структуре репозитория не стоит.

Кстати, под «первым» в `FirstAvailable` мы понимаем тот адрес, чей успешный ответ получили раньше. Порядок в файле мы потеряли. Число одновременных запросов ограничили именно тремя обработчиками. Один только `make(chan string, 3)` ограничил бы лишь число адресов в буфере.

#### Как прервать ожидание

А если перед повторной проверкой нужно подождать секунду? Вызов `time.Sleep` продолжит ждать, даже если пользователь уже ушёл. Воспользуемся тем же `select`.

```go
func waitRetry(ctx context.Context) error {
	timer := time.NewTimer(time.Second)
	defer timer.Stop()
	select {
	case <-timer.C:
		return nil
	case <-ctx.Done():
		return ctx.Err()
	}
}
```

При добавлении функции импортируем `time`. Если `waitRetry(ctx)` вернула ошибку, повторный запрос уже не отправляем.

### Получение email из JWT

Сначала реализуем метод `Parse`, который из JWT достанет данные, определит валидные ли они и вернёт описанную структуру данных.

`pkg / jwt / jwt.go`
```Go
package jwt

import "github.com/golang-jwt/jwt/v5"

// сохранять в JWT будем почту
type JWTData struct {
	Email string
}

type JWT struct {
	Secret string
}

func NewJWT(secret string) *JWT {
	return &JWT{
		Secret: secret,
	}
}

func (j *JWT) Create(data JWTData) (string, error) {
	t := jwt.NewWithClaims(jwt.SigningMethodHS256, jwt.MapClaims{
		"email": data.Email,
	})
	s, err := t.SignedString([]byte(j.Secret))
	if err != nil {
		return "", err
	}
	return s, nil
}

// сохранять в JWT будем почту
func (j *JWT) Parse(token string) (bool, *JWTData) {
	// парсим JWT 
	t, err := jwt.Parse(token, func(t *jwt.Token) (interface{}, error) {
		return []byte(j.Secret), nil
	})
	if err != nil {
		return false, nil
	}
	
	// далее достаём email из Claims поля JWT
	email := t.Claims.(jwt.MapClaims)["email"]
	
	// далее возвращаем состояние валидности и полную JWTData, которую мы достали из JWT
	return t.Valid, &JWTData{
		Email: email.(string),
	}
}
```

Далее добавим парсер в middleware `IsAuthed`, который извне будет получать конфиг, чтобы достать секрет и парсить по нему токен

`pkg / middleware / auth.go`
```Go
								// добавляем конфиг
func IsAuthed(next http.Handler, config *configs.Config) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		authedHeader := r.Header.Get("Authorization")
		token := strings.TrimPrefix(authedHeader, "Bearer ")
		
		// далее добавим проверку валидности
		isValid, data := jwt.NewJWT(config.Auth.Secret).Parse(token)
		
		// прологируем данные
		fmt.Println(isValid)
		fmt.Println(data)
		
		next.ServeHTTP(w, r)
	})
}
```

Теперь нужно передать конфиг в хэндлере

`internal / link / handler.go`
```Go
type LinkHandlerDeps struct {
	LinkRepository *LinkRepository
	// добавляем конфигурацию в зависимости
	Config         *configs.Config
}

type LinkHandler struct {
	LinkRepository *LinkRepository
}

func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
	}
	router.HandleFunc("POST /link", handler.Create())

	// прокидываем конфиг в middleware
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update(), deps.Config))
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
}
```

И тут нам нужно передать зависимость в виде конфигурации в хэндлер

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()

	// Repositories
	linkRepository := link.NewLinkRepository(db)
	userRepository := user.NewUserRepository(db)

	// Services
	authService := auth.NewAuthService(userRepository)

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		// так же передадим конфигурацию в хэндлер ссылок
		Config:         conf,
	})
```

Теперь остаётся только добавить в авторизацию запись email в токен

`internal / auth / handler.go`
```Go
func (handler *AuthHandler) Login() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[LoginRequest](&w, r)
		if err != nil {
			return
		}
		
		email, err := handler.AuthService.Login(body.Email, body.Password)
		if err != nil {
			http.Error(w, err.Error(), http.StatusUnauthorized)
			return
		}
		
		// далее добавим передачу email в генерацию JWT
		token, err := jwt.NewJWT(handler.Config.Auth.Secret).Create(jwt.JWTData{
			Email: email,
		})
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		
		data := LoginResponse{
			Token: token,
		}
		
		res.Json(w, data, http.StatusOK)
	}
}

func (handler *AuthHandler) Register() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		body, err := req.HandleBody[RegisterRequest](&w, r)
		if err != nil {
			return
		}
		
		email, err := handler.AuthService.Register(body.Email, body.Password, body.Name)
		if err != nil {
			http.Error(w, err.Error(), http.StatusUnauthorized)
			return
		}
		
		// далее добавим передачу email в генерацию JWT
		token, err := jwt.NewJWT(handler.Config.Auth.Secret).Create(jwt.JWTData{
			Email: email,
		})
		if err != nil {
			http.Error(w, err.Error(), http.StatusInternalServerError)
			return
		}
		data := RegisterResponse{
			Token: token,
		}
		res.Json(w, data, http.StatusCreated)
	}
}
```

И на выходе при отправке авторизованного запроса, получим, что он валиден и почту смогли распарсить

```bash
> go run cmd/main.go

Server is listening on port 8081

true 
&{a2@a.ru}

2024/09/20 12:21:04 201 PATCH /Link/3 29.252208ms
```

Если передать невалидный токен и отправить запрос, то мы получим ошибку

```bash
› go run cmd/main.go

false
<nil>

2024/09/20 12:21:29 201 PATCH /Link/3 7.667333ms
```

### Запись в контекст

Далее нам нужно записать расшифрованную почту из JWT в контекст запроса. Для этого нам нужно будет полностью пересоздать request с новым контекстом

`pkg / middleware / auth.go`
```Go
package middleware

import (
	"context"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/pkg/jwt"
	"net/http"
	"strings"
)

// инициализируем ключ
type key string

// создаём константу с ключами контекста
const (
	ContextEmailKey key = "ContextEmailKey"
)

func IsAuthed(next http.Handler, config *configs.Config) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		authedHeader := r.Header.Get("Authorization")
		token := strings.TrimPrefix(authedHeader, "Bearer ")
		
		// берём data
		_, data := jwt.NewJWT(config.Auth.Secret).Parse(token)
		// создаём новый контекст на базе контекста из оригинального запроса
		ctx := context.WithValue(r.Context(), ContextEmailKey, data.Email)
		
		// генерируем новый запрос с новым контекстом
		req := r.WithContext(ctx)
		
		// передаём новый request в middleware
		next.ServeHTTP(w, req)
	})
}
```

#### Чтение из контекста

Далее нам нужно будет просто прочитать значение из контекста `request` в хэндлере

`internal / link / handler.go`
```Go
func (handler *LinkHandler) Update() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// получаем email из контекста
		email, ok := r.Context().Value(middleware.ContextEmailKey).(string)
		if ok {
			fmt.Println(email)
		}
		
		body, err := req.HandleBody[LinkUpdateRequest](&w, r)
		if err != nil {
			return
		}
		
		idString := r.PathValue("id")
		id, err := strconv.ParseUint(idString, 10, 32)
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		link, err := handler.LinkRepository.Update(&Link{
			Model: gorm.Model{ID: uint(id)},
			Url:   body.Url,
			Hash:  body.Hash,
		})
		if err != nil {
			http.Error(w, err.Error(), http.StatusBadRequest)
			return
		}
		
		res.Json(w, link, 201)
	}
}
```

### Unauthed

Далее нам нужно реализовать отбивку неавторизованных запросов. Для этого нам нужно реализовать в middleware guard по статусам. 

`pkg / middleware / auth.go`
```Go
// функция для автоматической записи неавторизованного статуса 
func writeUnauthed(w http.ResponseWriter) {
	// записываем статус код
	w.WriteHeader(http.StatusUnauthorized)
	// записываем текст ответа
	// StatusText переводит код статуса в текст
	w.Write([]byte(http.StatusText(http.StatusUnauthorized)))
}

func IsAuthed(next http.Handler, config *configs.Config) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		// если нет заголовка авторизации, то отбиваем запрос
		authedHeader := r.Header.Get("Authorization")
		if !strings.HasPrefix(authedHeader, "Bearer ") {
			writeUnauthed(w)
			return
		}
		
		token := strings.TrimPrefix(authedHeader, "Bearer ")

		// если вернулся невалидный токен, то отбиваем запрос
		isValid, data := jwt.NewJWT(config.Auth.Secret).Parse(token)
		if !isValid {
			writeUnauthed(w)
			return
		}
		
		ctx := context.WithValue(r.Context(), ContextEmailKey, data.Email)
		req := r.WithContext(ctx)
		
		next.ServeHTTP(w, req)
	})
}
```

И в итоге мы получаем такую последовательность: 

1) Неверная авторизация

![](../../_png/Pasted%20image%2020260711211514.png)

2) Верная авторизация

![](../../_png/Pasted%20image%2020260711211451.png)

3) Неавторизованный запрос

![](../../_png/Pasted%20image%2020260711211636.png)



## Продвинутая работа с БД

### Что под капотом у GORM

Давайте вернёмся к [[#Получение ссылки|GetByHash]]. Чтобы перенаправить пользователя, нам по сути нужна одна строка с URL. Как получить её, если убрать из репозитория `First` и написать SQL самим?

Для этого в стандартной библиотеке есть `database/sql`. А где мы уже им воспользовались? Возьмём наш `dbInstance`, который создали через `db.NewDb(conf)`.

```go
pool, err := dbInstance.DB.DB()
if err != nil {
	return err
}
fmt.Println(pool.Stats().OpenConnections)
```

Первый `DB` - встроенное поле `*gorm.DB`, а второй `DB()` - метод, который в нашем случае вернул `*sql.DB`. Это пул соединений. Если два пользователя одновременно откроют ссылку, мы можем взять два соединения из одного пула. Новое подключение к базе в каждом хэндлере создавать не нужно.

#### PostgreSQL и pgx

А если GORM у нас вообще нет? Для эксперимента сделаем отдельный вариант репозитория. Подключимся к той же учебной базе и воспользуемся драйвером `pgx` через его адаптер для `database/sql`.

```bash
go get github.com/jackc/pgx/v5/stdlib
```

`pkg / db / sql.go`
```go
package db

import (
	"context"
	"database/sql"
	"time"

	_ "github.com/jackc/pgx/v5/stdlib"
)

func OpenSQL(ctx context.Context, dsn string) (*sql.DB, error) {
	pool, err := sql.Open("pgx", dsn)
	if err != nil {
		return nil, err
	}
	pool.SetMaxOpenConns(10)
	pool.SetMaxIdleConns(3)
	pool.SetConnMaxLifetime(30 * time.Minute)

	pingCtx, cancel := context.WithTimeout(ctx, 3*time.Second)
	defer cancel()
	if err := pool.PingContext(pingCtx); err != nil {
		pool.Close()
		return nil, err
	}
	return pool, nil
}
```

Что делает `_` перед импортом? Без него получили бы ошибку неиспользуемого импорта, а если вообще убрать строчку, то в отдельной программе без других импортов драйвера увидим `sql: unknown driver "pgx" (forgotten import?)`.

До вызова `main` Go инициализирует импортированные пакеты. Внутри пакета сначала инициализируются переменные, потом вызываются функции `init`. Вот в `init` адаптер и регистрирует драйвер. Мы пользуемся результатом инициализации, хотя напрямую из пакета ничего не вызываем.

Передадим в `OpenSQL` нашу строку `conf.Db.Dsn`. `sql.Open` может вернуть пул даже с выключенным PostgreSQL. Поэтому и добавили `PingContext`. Выставили для примера до 10 открытых соединений, из них до 3 простаивающих. Подбираем эти значения с учётом количества инстансов приложения и лимита самой БД. Закрываем пул через `pool.Close()` при остановке приложения. Если взяли готовый пул у GORM, второй через `OpenSQL` не создаём.

#### Получение одной ссылки

Дальше используем версию модели `Link` с полями `Url` и `Hash`, как в хэндлере редиректа. Если в первой миграции поле ещё называлось `Link`, то колонка будет `link`. Сверяемся со схемой перед запросом.

`internal / link / sql.go`
```go
package link

import (
	"context"
	"database/sql"
	"errors"
)

type SQLRepository struct {
	DB *sql.DB
}

var ErrLinkNotFound = errors.New("ссылка не найдена")

func (repo *SQLRepository) Resolve(ctx context.Context, hash string) (string, error) {
	var address string
	err := repo.DB.QueryRowContext(ctx,
		"SELECT url FROM links WHERE hash = $1 AND deleted_at IS NULL", hash,
	).Scan(&address)
	if errors.Is(err, sql.ErrNoRows) {
		return "", ErrLinkNotFound
	}
	return address, err
}
```

Почему дописали `deleted_at IS NULL`? Раньше это за нас делал GORM. Мы же реализовали мягкое удаление. Если убрать условие, то удалённая ссылка снова начнёт открываться.

`$1` - место для первого параметра PostgreSQL. Сам `hash` передаём отдельным аргументом. В `Scan` указываем, куда положить результат. На этом же этапе узнаём, что строк нет. Теперь в `GoTo` можем отдельно вернуть 404 для `ErrLinkNotFound` и 500 при ошибке базы. В качестве контекста передаём `r.Context()`.

#### Получение нескольких ссылок

А если в нашем кабинете нужно вывести последние 10 ссылок? `QueryRowContext` возьмёт только первую строку. Поменяем его на `QueryContext`.

```go
func (repo *SQLRepository) Recent(ctx context.Context, limit int) ([]string, error) {
	rows, err := repo.DB.QueryContext(ctx,
		"SELECT url FROM links WHERE deleted_at IS NULL ORDER BY id DESC LIMIT $1", limit)
	if err != nil {
		return nil, err
	}
	defer rows.Close()

	var urls []string
	for rows.Next() {
		var address string
		if err := rows.Scan(&address); err != nil {
			return nil, err
		}
		urls = append(urls, address)
	}
	return urls, rows.Err()
}
```

`Next` вернул `false`. Закончились ссылки или мы потеряли соединение на пятой строке? Это нам и скажет `rows.Err()`. Если прервём обход раньше, `defer rows.Close()` освободит занятые ресурсы.

#### Транзакция

Давайте добавим массовый импорт из утилиты закладок. Условие такое - либо сохранили всю пачку, либо не добавили ни одной ссылки. У второй ссылки хэш совпал с уже существующим. Что теперь делать с первой?

```go
func (repo *SQLRepository) Import(ctx context.Context, links []Link) (err error) {
	tx, err := repo.DB.BeginTx(ctx, nil)
	if err != nil {
		return err
	}
	defer func() {
		if rollbackErr := tx.Rollback(); rollbackErr != nil && !errors.Is(rollbackErr, sql.ErrTxDone) {
			err = errors.Join(err, rollbackErr)
		}
	}()

	for _, item := range links {
		_, err := tx.ExecContext(ctx,
			"INSERT INTO links (url, hash, created_at, updated_at) VALUES ($1, $2, NOW(), NOW())",
			item.Url, item.Hash)
		if err != nil {
			return err
		}
	}
	return tx.Commit()
}
```

Теперь при ошибке на второй итерации выйдем через `return err` и отработает `Rollback`. При успехе вернём результат `Commit`, так как на этом этапе тоже может произойти ошибка. После успешного коммита отложенному `Rollback` уже нечего откатывать. Поэтому пропускаем `sql.ErrTxDone`. Если не смогли ни записать данные, ни откатить изменения, через `errors.Join` вернём обе ошибки.

Важный момент - все записи выполняем через `tx`. Если внутри цикла написать `repo.DB.ExecContext`, то запрос уйдёт через пул мимо нашей транзакции. Проверить можно на двух ссылках с одинаковым новым хэшем. После ошибки вызов `Resolve` для этого хэша должен вернуть `ErrLinkNotFound`.

Если результатом запроса должна быть строка, используем уже знакомый `QueryRowContext`. Например, для получения нового id в PostgreSQL.

```go
var id int64
err := repo.DB.QueryRowContext(ctx,
	"INSERT INTO links (url, hash, created_at, updated_at) VALUES ($1, $2, NOW(), NOW()) RETURNING id",
	item.Url, item.Hash,
).Scan(&id)
```

А вот для мягкого удаления строки нам достаточно `ExecContext`. При этом успешное выполнение запроса ещё не означает, что мы что-то удалили.

```go
func (repo *SQLRepository) Delete(ctx context.Context, hash string) error {
	res, err := repo.DB.ExecContext(ctx,
		"UPDATE links SET deleted_at = NOW() WHERE hash = $1 AND deleted_at IS NULL", hash)
	if err != nil {
		return err
	}
	n, err := res.RowsAffected()
	if err != nil {
		return err
	}
	if n == 0 {
		return ErrLinkNotFound
	}
	return nil
}
```

Вызовем `Delete` второй раз с тем же хэшем. Вот тут и получим 0 изменённых строк. Дальше вернёмся к GORM и посмотрим, как собрать запрос для списка ссылок через ORM.

### Формирование запроса

Формирование запроса к БД через ORM будет строиться похожим образом, как это бы выглядело, если бы мы писали свой запрос в базу

```SQL
SELECT * FROM "Links"    # таблица, откуда будут браться данные
WHERE deleted_at IS null # условие, по которому ищем
ORDER BY id ASC          # сортировка по полю id в порядке восхождения записи (1, 2, 3...)
LIMIT 5                  # лимит выдаваемых записей (для пагинации)
OFFSET 0                 # смещение поиска (как раз смещение пагинации)
```

### Limit и offset

GORM позволяет строить продвинутые цепочки запросов подобные стандартным SQL запросам. 

Нам нужно реализовать получение списка ссылок с пагианцией. В этом нам поможет наш предыдущий запрос, так как у нас тут по паттерну Builder будет собираться запрос. 

`internal / link / repository.go`
```Go
// получаем извне limit и offset 
func (repo *LinkRepository) GetAll(limit, offset int) []Link {
	// заполнять результат будем сюда
	var links []Link
	
	repo.Database.
		// таблица ссылок
		Table("links").
		// где дата удаления == null
		Where("deleted_at IS null").
		// сортируем 
		Order("id ASC").
		Limit(limit).
		Offset(offset).
		Scan(&links)
		
	return links
}
```


### Count

С таким запросом, база данных вернёт нам число записей, которые удовлетворяют нашему условию 

```SQL
SELECT COUNT (*)
FROM "links"
WHERE deleted_at IS null
```

И имплементация в коде будет выглядеть подобным образом: 

`internal / link / repository.go`
```Go
func (repo *LinkRepository) Count() int64 {
	var count int64
	
	repo.Database.
		Table("links").
		Where("deleted_at is null").
		// получаем число записей
		Count(&count)
		
	return count
}
```

### Query параметры

Далее нам нужно реализовать авторизованную ручку, которая будет возвращать список из всех имеющихся ссылок. 

Получаем query параметр в запросе из `request.URL` объекта, который иммеет метод `Query`, который инстанциирует работу с query-параметрами и оттуда применяем метод `Get`, который позволяет получить сам параметр.  

Метод `strconv.Atoi` переводит string (получаемый из `Query.Get`) в int. 

`internal / link / handler.go`
```Go
func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
	}
	router.HandleFunc("POST /link", handler.Create())
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update(), deps.Config))
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
	
	// получаем все ссылки
	router.Handle("GET /link", middleware.IsAuthed(handler.GetAll(), deps.Config))
}

// ручка для получения всех ссылок
func (handler *LinkHandler) GetAll() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// достаём параметр limit из Query
		limit, err := strconv.Atoi(r.URL.Query().Get("limit"))
		
		if err != nil {
			http.Error(w, "Invalid limit", http.StatusBadRequest)
			return
		}
	}
}
```

#### Список ссылок

Добавим тип, который будет описывать возвращаемую структуру

`internal/link/payload.go`
```Go
package link

type LinkCreateRequest struct {
	Url string `json:"url" validate:"required,url"`
}

type LinkUpdateRequest struct {
	Url  string `json:"url" validate:"required,url"`
	Hash string `json:"hash,omitempty"`
}

// структура ответа для get all
type GetAllLinksResponse struct {
	Links []Link `json:"links"`
	Count int64  `json:"count"`
}
```

Далее нужно доработать ручку, которая вернёт нам количество ссылок и все ссылки по ограничителям

`internal / link / handler.go`
```Go
func (handler *LinkHandler) GetAll() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// парсим и берём limit и offset
	
		limit, err := strconv.Atoi(r.URL.Query().Get("limit"))
		if err != nil {
			http.Error(w, "Invalid limit", http.StatusBadRequest)
			return
		}
		
		offset, err := strconv.Atoi(r.URL.Query().Get("offset"))
		if err != nil {
			http.Error(w, "Invalid offset", http.StatusBadRequest)
			return
		}
		
		// получаем список ссылок
		links := handler.LinkRepository.GetAll(limit, offset)
		// получаем количество ссылок
		count := handler.LinkRepository.Count()
		
		// формируем структуру ответа
		res.Json(w, GetAllLinksResponse{
			Links: links,
			Count: count,
		}, 200)
	}
}
```

![](../../_png/Pasted%20image%2020260715200641.png)

### Один ко многим

Далее нам нужно будет реализовать модуль статистики в приложении. Связь будет один ко многим, так как у нас будут разные статистики для одной ссылки. 

Добавляем саму модель статистики, которая будет иметь ключ в виде id ссылки, клики и дата

Для сохранения только даты без времени, нужно воспользоваться библиотекой `gorm.io/datatypes` из Gorm, из которой нужно будет взять кастомный тип `Date`

`internal / stat / model.go`
```Go
package stat

import (
	"gorm.io/datatypes"
	"gorm.io/gorm"
)

type Stat struct {
	gorm.Model
	LinkId uint           `json:"link_id"`
	Clicks int            `json:"clicks"`
	
	// храним только дату без времени
	Date   datatypes.Date `json:"date"`
}
```

Далее добавим в модель ссылки объекты статистики с явным описанием зависимостей для GORM: 

- `constraint` - зависимость
	- `OnUpdate:CASCADE` - обновление ссылки каскадно обновит все подвязанные stats
	- `OnDelete:SET NULL` - установим статистику null, если удалится ссылка 

`internal / link / model.go`
```Go
import (
	"ZeiZel/gomple/internal/stat"
	"math/rand"

	"gorm.io/gorm"
)

type Link struct {
	gorm.Model
	Url   string      `json:"url"`
	Hash  string      `json:"hash" gorm:"uniqueIndex"`
	Stats []stat.Stat `gorm:"constraint:OnUpdate:CASCADE,OnDelete:SET NULL;"`
}
```

Далее нужно добавить новую статистику в миграцию 

`migrations / auto.go`
```Go
func main() {
	err := godotenv.Load(".env")
	if err != nil {
		panic(err)
	}
	db, err := gorm.Open(postgres.Open(os.Getenv("DSN")), &gorm.Config{})
	if err != nil {
		panic(err)
	}
	
											   // миграция в статистике
	db.AutoMigrate(&link.Link{}, &user.User{}, &stat.Stat{})
}
```

Далее остаётся мигрировать данные

```bash
go run ./migrations/auto.go
```

### Добавление клика

Далее нам нужно будет реализовать репозиторий, который будет сохранять статистику по ссылкам. Первое, что мы реализуем - это отслеживание клика по ссылке. 

`internal / stat / repository.go`
```Go
package stat

import (
	"ZeiZel/gomple/pkg/db"
	"time"

	"gorm.io/datatypes"
)

type StatRepository struct {
	*db.Db
}

func NewStatRepository(db *db.Db) *StatRepository {
	return &StatRepository{
		Db: db,
	}
}

// добавление клика ссылке
func (repo *StatRepository) AddClick(linkId uint) {
	// статистика
	var stat Stat
	// текущая дата
	currentDate := datatypes.Date(time.Now())
	// ищем в базе данных уже существующую статистику по данной ссылке
	repo.Db.Find(&stat, "link_id = ? and date = ?", linkId, currentDate)
	
	// если ID статистики = 0, то нужно создать записо со стистикой
	if stat.ID == 0 {
		repo.Db.Create(&Stat{
			LinkId: linkId,
			Clicks: 1,
			Date:   currentDate,
		})
	} else {
		// если статистика уже существует, то нужно просто увеличить каунтер кликов
		stat.Clicks += 1
		repo.Db.Save(&stat)
	}
}
```

#### А если одновременно кликнули два пользователя

Помним [[#Гонка данных|пример со счётчиком]]? Один запрос прочитал из БД 5 кликов, второй тоже прочитал 5. Оба сохранили 6. Здесь даже `go test -race` может ничего не показать. Мы потеряли изменение в базе, а общей переменной в памяти Go вообще не было.

Если у нас несколько экземпляров приложения, то `sync.Mutex` у каждого будет свой. Давайте перенесём увеличение счётчика в сам PostgreSQL. Для начала договоримся, что у ссылки одна запись на дату. На учебной базе без дублей добавим ограничение уникальности.

```sql
CREATE UNIQUE INDEX stats_link_date ON stats (link_id, date);
```

И теперь вместо `Find` и последующего `Save` можно передать в `ExecContext` один запрос.

```sql
INSERT INTO stats (link_id, date, clicks, created_at, updated_at)
VALUES ($1, $2, 1, NOW(), NOW())
ON CONFLICT (link_id, date)
DO UPDATE SET clicks = stats.clicks + 1, updated_at = NOW();
```

Первым параметром передадим id ссылки, вторым - день, за который считаем статистику. Если два клика были первыми за день, один запрос создаст строку, второй увеличит значение в ней. Здесь предполагаем, что дневную статистику не удаляем мягко. Для уже заполненной таблицы перед созданием индекса нужно проверить, нет ли нескольких строк на одну пару.

#### Простое добавление

Сначала имплементируем простой вариант добавления статистики по кликам по ссылке. Это будет инжект репозитория прямо в `NewLinkHandler`. 

Сначала укажем, какую зависимость мы принимаем извне и имплементируем вызов метода `AddClick` в `GoTo` переходе по ссылке

`internal / link / handler.go`
```Go
import (
	"fmt"
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/stat"
	"ZeiZel/gomple/pkg/middleware"
	"ZeiZel/gomple/pkg/req"
	"ZeiZel/gomple/pkg/res"
	"net/http"
	"strconv"

	"gorm.io/gorm"
)

type LinkHandlerDeps struct {
	LinkRepository *LinkRepository
	// добавляем зависимость
	StatRepository *stat.StatRepository
	Config         *configs.Config
}

type LinkHandler struct {
	LinkRepository *LinkRepository
	// добавляем зависимость
	StatRepository *stat.StatRepository
}

func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
		
		// Внедряем зависимость из списка пропсов
		StatRepository: deps.StatRepository,
	}
	router.HandleFunc("POST /link", handler.Create())
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update(), deps.Config))
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
	router.Handle("GET /link", middleware.IsAuthed(handler.GetAll(), deps.Config))
}

func (handler *LinkHandler) GoTo() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		hash := r.PathValue("hash")
		link, err := handler.LinkRepository.GetByHash(hash)
		if err != nil {
			http.Error(w, err.Error(), http.StatusNotFound)
			return
		}
		
		// добавляем статистику по клику на ссылку
		handler.StatRepository.AddClick(link.ID)
		
		http.Redirect(w, r, link.Url, http.StatusTemporaryRedirect)
	}
}

```

И в самом конце остаётся просто добавить зависимость в `main`

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()

	// Repositories
	linkRepository := link.NewLinkRepository(db)
	userRepository := user.NewUserRepository(db)
	statRepository := stat.NewStatRepository(db)

	// Services
	authService := auth.NewAuthService(userRepository)

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		// внедряем репозиторий статистики в хжндлер ссылок
		StatRepository: statRepository,
		Config:         conf,
	})
```

>[!warning] Реализованный тут подход будет не совсем корректным, так как если мы решим импортировать зависимость из Link внутри Stat, то столкнёмся с круговыми зависимостями. 
>Когда мы импортируем зависимость из внешнего модуля, мы должны импортировать по интерфейсу, а не по конкретной реализованной структуре другого пакета.

### Правильный DI

Правильный же путь по DI - это отвязка от конкретной реализации и переход на удовлетворение интерфейса. 

Для начала, выделим отдельный пакет `di`, который будет хранить в себе информацию по нашим DI инструментам. 

Реализуем `IStatRepository`, который будет собой представлять интерфейс с типизированным методом. Именно этот интерфейс мы будем использовать в `Link`, чтобы не импортировать напрямую `stat` и не создавать ошибку `circle-imports`. 

`pkg / di / interfaces.go`
```Go
package di

type IStatRepository interface {
	AddClick(linkId uint)
}
```

Далее нам нужно применить этот интерфейс в `link/handler` вместо прямого импорта `stat`. 

`internal / link / handler.go`
```Go
type LinkHandlerDeps struct {
	LinkRepository *LinkRepository
	StatRepository di.IStatRepository
	Config         *configs.Config
}

type LinkHandler struct {
	LinkRepository *LinkRepository
	StatRepository di.IStatRepository
}
```

Сразу нужно уточнить, что использовать интерфейсы для моделей, чтобы использовать трушный DI, у нас не получится, так как для того же GORM нужны именно структуры, которые копировать кодом не стоит. Тут лучше импортировать. 

![](../../_png/Pasted%20image%2020260717154243.png)

### Eventbus

Дальше у нас идёт проблема ценности - сейчас наш пользовать при переходе по ссылке ожидает, когда мы запишем клик в базу. Это крайне некорректный подход, так как целевое действие пользователя должно выполняться мгновенно. Запись же клика - это побочное действие. 

`internal / link / handler.go`
```Go
// это действие мы должны выполнять параллельно нашему основному, чтобы не задерживать пользователя
handler.StatRepository.AddClick(link.ID)

http.Redirect(w, r, link.Url, http.StatusTemporaryRedirect)
```

Мы можем попробвать эту команду выполнить просто горутиной, но у нас появится проблема со внешней коммуникацией, если нам нужно будет ответить, что не удалось выполнить действие. У нас образуется просто гора необработанных записей в базу. 

`internal / link / handler.go`
```Go
go handler.StatRepository.AddClick(link.ID)

http.Redirect(w, r, link.Url, http.StatusTemporaryRedirect)
```


Поэтому самым правильным решением для нас будет создание внешней шины ивентов, которая позволит на неё подписаться и прочитать сообщение. 

`pkg / event / eventbus.go`
```Go
package event

// структура самого события
type Event struct {
	Type string
	Data any
}

// структура шины событий
type EventBus struct {
	bus chan Event
}

// конструктор шины событий
func NewEventBus() *EventBus {
	return &EventBus{
		bus: make(chan Event),
	}
}

// метод добавления ивента
func (e *EventBus) Publish(event Event) {
	e.bus <- event
}

// метод подписки на ивенты
func (e *EventBus) Subscribe() <-chan Event {
	return e.bus
}
```

Обрати внимание на направление канала из [[#Направление и буфер канала]]. Через результат `Subscribe` мы можем только читать. А если два сервиса вызовут `Subscribe()`, получат ли оба один и тот же клик? Нет. Мы вернули один и тот же канал, поэтому сообщение заберёт один из читателей. Для рассылки каждому подписчику понадобятся отдельные каналы.

У нашего `bus` нет буфера. Если никто не читает, `Publish` будет ждать. Вызов через `go` позволит вернуть редирект, но сама отправка останется висеть. Поэтому ниже нам понадобится запущенный потребитель. При остановке приложения сначала нужно дождаться отправителей, потом закрыть канал и дать потребителю дочитать события.

### Отправка события

Далее нам нужно научиться отправлять события статистики в шину. Читать научимся чуть позже. 

Сначала создадим константу с наименованием события. 

`pkg / event / eventbus.go`
```Go
ackage event

const (
	EventLinkVisited = "link.visited"
)
```

Далее нужно будет имплементировать шину в хэндлер ссылок. Сейчас мы уходим от того, чтобы вызывать сам метод добавления статистики в пользу создания ивента в шине, который потом разберётся в отдельном месте. 

`internal / link / handler.go`
```Go
type LinkHandlerDeps struct {
	LinkRepository *LinkRepository
	Config         *configs.Config
	// добавляем зависимость шины
	EventBus       *event.EventBus
}

type LinkHandler struct {
	LinkRepository *LinkRepository
	EventBus       *event.EventBus
}

func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
		// добавляем зависимость шины
		EventBus:       deps.EventBus,
	}
	router.HandleFunc("POST /link", handler.Create())
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update(), deps.Config))
	router.HandleFunc("DELETE /link/{id}", handler.Delete())
	router.HandleFunc("GET /{hash}", handler.GoTo())
	router.Handle("GET /link", middleware.IsAuthed(handler.GetAll(), deps.Config))
}

func (handler *LinkHandler) GoTo() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		hash := r.PathValue("hash")
		
		link, err := handler.LinkRepository.GetByHash(hash)
		
		if err != nil {
			http.Error(w, err.Error(), http.StatusNotFound)
			return
		}

		// И теперь мы НЕ вызываем метод, а кладём событие создания в шину 
		go handler.EventBus.Publish(event.Event{
			Type: event.EventLinkVisited,
			Data: link.ID,
		})
		
		http.Redirect(w, r, link.Url, http.StatusTemporaryRedirect)
	}
}
```

И в конце остаётся просто имплементировать создание шины ивентов и инжектнуть её в хэндлер ссылок

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()
	// создаём единую корневую шину
	eventBus := event.NewEventBus()

	linkRepository := link.NewLinkRepository(db)
	userRepository := user.NewUserRepository(db)

	authService := auth.NewAuthService(userRepository)

	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		Config:         conf,
		// и передаём 
		EventBus:       eventBus,
	})
```

### Получение события

Теперь нам нужно научиться ловить события, которые мы сгенерировали. Для этого нам нужно будет собрать отдельный сервис, который и будет отвечать за метод `AddClick`. Эта функция будет вызываться как горутина и запустит отслеживание создание ивента, чтобы потом его подхватить и выполнить запись. 

`internal / stat / service.go`
```Go
package stat

import (
	"ZeiZel/gomple/pkg/event"
	"log"
)

type StatServiceDeps struct {
	EventBus       *event.EventBus
	StatRepository *StatRepository
}

type StatService struct {
	EventBus       *event.EventBus
	StatRepository *StatRepository
}

func NewStatService(deps *StatServiceDeps) *StatService {
	return &StatService{
		EventBus:       deps.EventBus,
		StatRepository: deps.StatRepository,
	}
}

func (s *StatService) AddClick() {
	// подписываемся на channel, который возвращает Subscribe метод
	for msg := range s.EventBus.Subscribe() {
		// если ивент равен тому, который мы ожидаем
		if msg.Type == event.EventLinkVisited {
			// достаём данные
			id, ok := msg.Data.(uint)
			if !ok {
				log.Fatalln("Bad EventLinkVisited Data: ", msg.Data)
				continue
			}
			// записываем в репозиторий нужный ивент
			s.StatRepository.AddClick(id)
		}
	}
}
```

#### Финал Eventbus

В конце нам остаётся только добавить репозиторий статистики, добавить его в сервис статистики и вызвать метод `AddClick` отдельной горутиной (чтобы не блокировать основной поток)

`cmd / main.go`
```Go
func main() {
	conf := configs.LoadConfig()
	db := db.NewDb(conf)
	router := http.NewServeMux()
	eventBus := event.NewEventBus() // глобальная очередь сообщений

	// Repositories
	linkRepository := link.NewLinkRepository(db)
	userRepository := user.NewUserRepository(db)
	statRepository := stat.NewStatRepository(db) // репозиторий статистики

	// Services
	authService := auth.NewAuthService(userRepository)
	statService := stat.NewStatService(&stat.StatServiceDeps{ // сервис статистики
		EventBus:       eventBus,
		StatRepository: statRepository,
	})

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		Config:         conf,
		EventBus:       eventBus,
	})

	// Middlewares
	stack := middleware.Chain(
		middleware.CORS,
		middleware.Logging,
	)

	server := http.Server{
		Addr:    ":8081",
		Handler: stack(router),
	}

	// поднимаем горутину, которая будет слушать очередь и выполнять добавление клика ссылкам
	go statService.AddClick()

	fmt.Println("Server is listening on port 8081")
	server.ListenAndServe()
}
```

#### Handler статистики

Далее нам нужно будет реализовать отдельный Handler для возврата статистики по ссылке. 

Тут нам нужно будет добавить авторизованную ручку `/stat`, которая вернёт статистику по ссылке. Фильтровать статистику будем по `by` (группировка), `from` (начальная дата) и `to` (конечная дата) параметрам. 

`internal / stat / handler.go`
```Go
package stat

import (
	"net/http"
	"time"

	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/pkg/middleware"
	"ZeiZel/gomple/pkg/res"
)

// константа с параметрами, по которым будем группировать
const (
	GroupByDay   = "day"
	GroupByMonth = "month"
)

type StatHandlerDeps struct {
	StatRepository *StatRepository
	Config         *configs.Config
}

type StatHandler struct {
	StatRepository *StatRepository
}

func NewStatHandler(router *http.ServeMux, deps StatHandlerDeps) {
	handler := &StatHandler{
		StatRepository: deps.StatRepository,
	}
	router.Handle("GET /stat", middleware.IsAuthed(handler.GetStat(), deps.Config))
}

func (h *StatHandler) GetStat() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		// парсим начальную дату в параметре query "from" формата yyyy-MM-dd
		from, err := time.Parse("2006-01-02", r.URL.Query().Get("from"))
		if err != nil {
			http.Error(w, "Invalid from param", http.StatusBadRequest)
			return
		}

		// так же парсим конечную дату
		to, err := time.Parse("2006-01-02", r.URL.Query().Get("to"))
		if err != nil {
			http.Error(w, "Invalid to param", http.StatusBadRequest)
			return
		}

		// формируем формат группировки статистики
		by := r.URL.Query().Get("by")
		if by != GroupByDay && by != GroupByMonth {
			http.Error(w, "Invalid by param", http.StatusBadRequest)
			return
		}

		// получаем статистику по ссылке (пока не реализован)
		stats := h.StatRepository.GetStats(by, from, to)

		// пишем в ответ запрос
		res.Json(w, stats, 200)
	}
}
```

> Далее нам нужно будет реализовать метод `GetStats` в репозитории статистики 

И добавляем новый handler к нашему роутеру 

`main.go`
```Go
	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		Config:         conf,
		EventBus:       eventBus,
	})
	
	// 
	stat.NewStatHandler(router, stat.StatHandlerDeps{
		StatRepository: statRepository,
		Config:         conf,
	})
```

### Group by

- Функция `to_char` позволяет привести один тип данных к тому, который нам нужен. Поле даты будем форматировать в `ГОД-МЕСЯЦ`. Конструкция `AS` позволит сохранить это с определённым именем и использовать это вдальнейшем. 
- Функция `sum` будет суммировать клики по записям. 
- `GROUP BY` - это сущность, которая описывает, по какому значению мы будем группировать записи. Конкретно в нашем примере, она позволит собирать 

```SQL
SELECT to_char(date, 'YYYY-MM') AS period, sum(clicks) FROM stats
WHERE date BETWEEN '01/01/2025' AND '01/01/2027'
GROUP BY period
ORDER BY period
```

И в выводе получим сгруппированные по дате ссылки

```bash
 period  | sum 
---------+-----
 2026-07 |   2
 2026-08 |   2
(2 rows)
```

### Group by в GORM

Далее, имплементируем запрос данных по кликам за определённый период прямо в Go приложении через ресты. 

Сначала соберём структуру нашего ответа: 

`internal / stat / payload.go`
```Go
package stat

type GetStatResponse struct {
	Period string `json:"period"`
	Sum    int    `json:"sum"`
}
```

Далее имплементируем метод репозитория, который позволит нам фильтровать данные. 

`internal / stat / repository.go`
```Go
func (repo *StatRepository) GetStats(by string, from, to time.Time) []GetStatResponse {
	var stats []GetStatResponse
	var selectQuery string
	
	// формируем строку группировки по by параментру и используем константы из handler
	switch by {
	case GroupByDay:
		selectQuery = "to_char(date, 'YYYY-MM-DD') as period, sum(clicks)"
	case GroupByMonth:
		selectQuery = "to_char(date, 'YYYY-MM') as period, sum(clicks)"
	}
	
	// из таблицы статистика
	repo.DB.Table("stats").
		// берём данные по нашей собранный строке группировки
		Select(selectQuery).
		// где выбираем записи по датам "от" и "до"
		Where("date BETWEEN ? AND ?", from, to).
		Group("period"). // с группировкой
		Order("period"). // и сортировкой по полю периода
		// и в конце сохраняем в переменную
		Scan(&stats)
		
	return stats
}
```

Теперь у нас заведётся Rest с ответами по статистике ссылке. Ранее мы уже вызывали `GetStats` в хэндлере. 

В итоге получим такой ответ с сервера: 

```JSON
Status: 200 OK
Content-Length: 60 B
URL: http://localhost:8081/stat?by=month&from=2026-01-01&to=2027-01-01
Duration: 185ms

[
  {
    period: "2026-07",
    sum: 2
  },
  {
    period: "2026-08",
    sum: 2
  }
]
```

### GORM Session

В GORM существует такая сущность, как сессии. 

Первый пример. Мы можем создать базу для запроса и относительно неё повторять операции. 

```Go
func (repo *LinkRepository) GetAll(limit, offset int) []Link {
	var links []Link

	query := repo.Database.Table("links").
		Where("deleted_at IS null").Session(&gorm.Session{})

	query.
		Order("id ASC").
		Limit(limit).
		Offset(offset).
		Scan(&links)

	query.Count()

	return links
}
```

Второй пример. Мы можем расширять запросы с помощью сессий. Если у нас ECommerce и приложение с большим количеством фильтров, то мы можем через условие добавлять фильтры к нашему запросу в базу. 

```Go
func (repo *StatRepository) GetStats(by string, from, to time.Time) []GetStatResponse {
	var stats []GetStatResponse
	var selectQuery string
	switch by {
	case GroupByDay:
		selectQuery = "to_char(date, 'YYYY-MM-DD') as period, sum(clicks)"
	case GroupByMonth:
		selectQuery = "to_char(date, 'YYYY-MM') as period, sum(clicks)"
	}

	// база запроса
	query := repo.DB.Table("stats").
		Select(selectQuery).Session(&gorm.Session{})

	// условное добавление блока в запрос сессии
	if true {
		query.Where("count > 10")
	}

	// остальная обязательная часть
	query.
		Where("date BETWEEN ? AND ?", from, to).
		Group("period").
		Order("period").
		Scan(&stats)

	return stats
}
```

>[!info] GORM Сессии - это важный инструмент для формирования сложных запросов к БД  



### SQLite и MySQL

Мы уже умеем сохранять ссылки в PostgreSQL. А что, если я хочу пользоваться своими закладками в консоли без поднятия сервера БД? Можно вернуться к JSON. Но ведь нам уже удобно искать по хэшу и проверять его уникальность через базу.

Возьмём для утилиты SQLite. База будет лежать в одном локальном файле. Возникает вопрос - сколько кода из [[#Что под капотом у GORM|database/sql]] мы сможем переиспользовать, если потом унесём закладки в MySQL?

Для начала оставим от ссылки только id, хэш и адрес. Это отдельная таблица для нашей утилиты, миграции сокращателя не трогаем.

```bash
go get github.com/mattn/go-sqlite3
```

`bookmarks / main.go`
```go
package main

import (
	"context"
	"database/sql"
	"fmt"
	"log"
	"os"
	"time"

	_ "github.com/mattn/go-sqlite3"
)

const schema = `CREATE TABLE IF NOT EXISTS bookmarks (
	id INTEGER PRIMARY KEY,
	hash TEXT NOT NULL UNIQUE,
	url TEXT NOT NULL
)`

func add(ctx context.Context, db *sql.DB, hash, address string) (int64, error) {
	res, err := db.ExecContext(ctx,
		"INSERT INTO bookmarks (hash, url) VALUES (?, ?)", hash, address)
	if err != nil {
		return 0, err
	}
	return res.LastInsertId()
}

func run(ctx context.Context, db *sql.DB) error {
	if err := db.PingContext(ctx); err != nil {
		return err
	}
	if _, err := db.ExecContext(ctx, schema); err != nil {
		return err
	}
	id, err := add(ctx, db, "go", "https://go.dev")
	if err != nil {
		return err
	}
	var address string
	err = db.QueryRowContext(ctx,
		"SELECT url FROM bookmarks WHERE id = ?", id).Scan(&address)
	if err != nil {
		return err
	}
	fmt.Println(id, address)
	return nil
}

func main() {
	db, err := sql.Open("sqlite3", os.Getenv("SQLITE_DSN"))
	if err != nil {
		log.Print(err)
		return
	}
	defer db.Close()
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := run(ctx, db); err != nil {
		log.Print(err)
	}
}
```

```bash
SQLITE_DSN='./bookmarks.db?_busy_timeout=3000' CGO_ENABLED=1 go run ./bookmarks
```

На чистой базе получим `1 https://go.dev`. Запустим повторно и увидим `UNIQUE constraint failed: bookmarks.hash`. Значит база сохранилась и наш хэш уже занят.

У этого драйвера есть нюанс - для сборки потребуется CGO и C-компилятор. А у самой SQLite одновременно писать в файл может только один писатель. Через `_busy_timeout` дали время подождать занятую базу. Увеличение пула не позволит одновременно выполнять несколько транзакций записи, поэтому держим их короткими.

#### Перенос в MySQL

Теперь дадим доступ к закладкам второму приложению через общий сервер MySQL. Создадим для примера отдельную пустую базу, передадим строку подключения в `MYSQL_DSN` и поменяем драйвер.

```bash
go get github.com/go-sql-driver/mysql
```

```go
import _ "github.com/go-sql-driver/mysql"
```

В `main` заменим открытие базы на `db, err := sql.Open("mysql", os.Getenv("MYSQL_DSN"))`. Драйвер ожидает строку вида `user:password@tcp(host:3306)/dbname`. Как и с PostgreSQL, реальные данные подключения в код и логи не кладём.

Осталось поменять создание таблицы. В SQLite `INTEGER PRIMARY KEY` позволял нам не передавать id. Для MySQL явно укажем `AUTO_INCREMENT`.

```go
const schema = `CREATE TABLE IF NOT EXISTS bookmarks (
	id BIGINT PRIMARY KEY AUTO_INCREMENT,
	hash VARBINARY(64) NOT NULL UNIQUE,
	url TEXT NOT NULL
)`
```

Почему `VARBINARY`? Мы генерировали хэш из букв в двух регистрах. Если сравнение строк в базе регистронезависимое, то для `go` и `Go` получим конфликт. Здесь нам важно точное совпадение байтов.

А вот `run` и `add` оставили как есть. Оба драйвера принимают `?` и позволяют получить id через `LastInsertId`. Для PostgreSQL выше нам понадобились `$1`, `$2` и `RETURNING id`. Интерфейс для работы с БД общий, особенности SQL остаются у конкретной базы.

### MongoDB

Помним, что в менеджере паролей у нас был второй провайдер? Давайте так же попробуем заменить хранилище закладок, но на этот раз вообще без SQL.

У нас есть структура, которую хочется сохранить целиком. В MongoDB для этого есть документы. Сгруппируем их в коллекцию `bookmarks`, а хэш положим прямо в `_id`. Тогда второй документ с тем же хэшем добавить не получится, отдельный уникальный индекс для него создавать не нужно.

```bash
go get go.mongodb.org/mongo-driver/v2/mongo
```

`bookmarks / mongo.go`
```go
package main

import (
	"context"
	"errors"
	"fmt"
	"time"

	"go.mongodb.org/mongo-driver/v2/bson"
	"go.mongodb.org/mongo-driver/v2/mongo"
	"go.mongodb.org/mongo-driver/v2/mongo/options"
)

type Bookmark struct {
	Hash string `bson:"_id"`
	URL  string `bson:"url"`
}

func runMongo(ctx context.Context, uri string) (err error) {
	client, err := mongo.Connect(options.Client().ApplyURI(uri))
	if err != nil {
		return err
	}
	defer func() {
		closeCtx, cancel := context.WithTimeout(context.Background(), 3*time.Second)
		defer cancel()
		err = errors.Join(err, client.Disconnect(closeCtx))
	}()
	if err := client.Ping(ctx, nil); err != nil {
		return err
	}

	links := client.Database("demo").Collection("bookmarks")
	item := Bookmark{Hash: "go", URL: "https://go.dev"}
	if _, err := links.InsertOne(ctx, item); err != nil {
		return err
	}

	filter := bson.M{"_id": item.Hash}
	update := bson.M{"$set": bson.M{"url": "https://go.dev/doc/"}}
	if _, err := links.UpdateOne(ctx, filter, update); err != nil {
		return err
	}

	var saved Bookmark
	err = links.FindOne(ctx, filter).Decode(&saved)
	if errors.Is(err, mongo.ErrNoDocuments) {
		return fmt.Errorf("закладка %s: %w", item.Hash, err)
	}
	if err != nil {
		return err
	}
	fmt.Println(saved.URL)
	return nil
}
```

Для запуска с доступной MongoDB заменим `main` в `main.go`. Теперь `os.Getenv` берёт URI из `MONGODB_URI`.

```go
func main() {
	ctx, cancel := context.WithTimeout(context.Background(), 5*time.Second)
	defer cancel()
	if err := runMongo(ctx, os.Getenv("MONGODB_URI")); err != nil {
		log.Print(err)
	}
}
```

На первом запуске увидим `https://go.dev/doc/`. А в `item.URL` всё ещё лежит старый адрес. `UpdateOne` обновил документ в базе. Его новое значение мы только что вычитали обратно через `Decode`. При повторном запуске на той же коллекции остановимся уже на `InsertOne` с дублирующимся `_id`.

`bson` теги работают по тому же принципу, что и наши теги для JSON. `bson.M` - map, а если важен порядок полей, например при сортировке, есть `bson.D`. Чтобы вывести все закладки, попробуем получить курсор.

```go
func printBookmarks(ctx context.Context, links *mongo.Collection) error {
	cursor, err := links.Find(ctx, bson.D{})
	if err != nil {
		return err
	}
	defer cursor.Close(ctx)
	for cursor.Next(ctx) {
		var item Bookmark
		if err := cursor.Decode(&item); err != nil {
			return err
		}
		fmt.Println(item.Hash, item.URL)
	}
	return cursor.Err()
}
```

Получилась уже знакомая последовательность из `rows.Next`, `Scan` и `rows.Err`. Для удаления одной закладки есть `links.DeleteOne(ctx, filter)`, количество удалённых документов получим в `DeletedCount`. В серверном приложении `mongo.Client` со своим пулом создаём один раз. Для отключения завели отдельный контекст, так как время основного запроса к этому моменту уже могло закончиться.

## Тестирование API

### Виды тестирования

Виды тестирования преимущественно делятся на 4 типа: 

- e2e - полное приложение 
- integration - интеграция между разными сервисами
- service - целиковый микросервис
- unit - отдельные компоненты

![](../../_png/Pasted%20image%2020260802191204.png)

### Изменение приложения

Чтобы сделать приложение более тестируемопригодным под e2e, нужно вынести инициацлизацию app части приложения в отдельную функцию. Из неё мы будем получать все сущности приложения уже в самом тесте. 

`cmd / main.go`
```Go
package main

import (
	"fmt"
	"net/http"

	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/internal/link"
	"ZeiZel/gomple/internal/stat"
	"ZeiZel/gomple/internal/user"
	"ZeiZel/gomple/pkg/db"
	"ZeiZel/gomple/pkg/event"
	"ZeiZel/gomple/pkg/middleware"
)

func App() http.Handler {
	conf := configs.LoadConfig()
	dbInstance := db.NewDb(conf)
	router := http.NewServeMux()
	eventBus := event.NewEventBus()

	// Repositories
	linkRepository := link.NewLinkRepository(dbInstance)
	userRepository := user.NewUserRepository(dbInstance)
	statRepository := stat.NewStatRepository(dbInstance)

	// Services
	authService := auth.NewAuthService(userRepository)
	statService := stat.NewStatService(&stat.StatServiceDeps{
		EventBus:       eventBus,
		StatRepository: statRepository,
	})

	// Handler
	auth.NewAuthHandler(router, auth.AuthHandlerDeps{
		Config:      conf,
		AuthService: authService,
	})
	link.NewLinkHandler(router, link.LinkHandlerDeps{
		LinkRepository: linkRepository,
		Config:         conf,
		EventBus:       eventBus,
	})
	stat.NewStatHandler(router, stat.StatHandlerDeps{
		StatRepository: statRepository,
		Config:         conf,
	})

	go statService.AddClick()

	// Middlewares
	stack := middleware.Chain(
		middleware.CORS,
		middleware.Logging,
	)
	return stack(router)
}

func main() {
	app := App()
	server := http.Server{
		Addr:    ":8081",
		Handler: app,
	}

	fmt.Println("Server is listening on port 8081")

	err := server.ListenAndServe()
	if err != nil {
		fmt.Println("Server is failed to start")
		return
	}
}
```

### Как остановить HTTP сервер

Посмотрим на `main` выше. Что будет, если мы прямо во время выполнения `POST /link` нажмём `Ctrl+C`? Можем успеть сохранить ссылку, но не успеть ответить клиенту. Давайте сначала перестанем принимать новые подключения и дадим хэндлеру закончить запрос.

`cmd / main.go`
```go
func serve(handler http.Handler) error {
	stop, unsubscribe := signal.NotifyContext(context.Background(), os.Interrupt, syscall.SIGTERM)
	defer unsubscribe()

	server := &http.Server{
		Addr:              ":8081",
		Handler:           handler,
		ReadHeaderTimeout: 3 * time.Second,
		ReadTimeout:       10 * time.Second,
		WriteTimeout:      15 * time.Second,
		IdleTimeout:       time.Minute,
		MaxHeaderBytes:    1 << 20,
	}
	done := make(chan error, 1)
	go func() {
		done <- server.ListenAndServe()
	}()

	select {
	case err := <-done:
		return err
	case <-stop.Done():
		unsubscribe()
	}

	ctx, cancel := context.WithTimeout(context.Background(), 10*time.Second)
	defer cancel()
	if err := server.Shutdown(ctx); err != nil {
		return errors.Join(err, server.Close())
	}
	if err := <-done; !errors.Is(err, http.ErrServerClosed) {
		return err
	}
	return nil
}

func main() {
	if err := serve(App()); err != nil {
		log.Print(err)
	}
}
```

К `net/http` нам понадобятся `context`, `errors`, `log`, `os`, `os/signal`, `syscall` и `time`. Таймауты взяли для примера под короткие запросы нашего API. `MaxHeaderBytes` ограничивает заголовки. Для тела запроса свой лимит задаётся через `http.MaxBytesReader`.

Зачем сразу два контекста? Сигнал уже отменил `stop`. Если мы создадим от него контекст на 10 секунд, он будет отменён с первой же секунды. Поэтому для `Shutdown` берём новый.

Есть ещё одна интересная особенность. Вызвали `Shutdown`, `ListenAndServe` уже вернул `http.ErrServerClosed`, а обработчики ещё могут работать. Поэтому ждём завершения самого `Shutdown` в основной горутине. Если же у нас просто занят порт, попадём в первый `case` и сразу увидим причину.

`Shutdown` не ждёт горутину статистики из [[#Eventbus]] и соединения, которые забрали у HTTP сервера через `Hijack`, например WebSocket. Для завершения записи кликов понадобится вынести из `App` ещё и управление шиной. Сначала дожидаемся всех `Publish`, закрываем канал, ждём выхода из `StatService.AddClick` и только потом закрываем пул БД. Один вызов `Shutdown` этого за нас не сделает.

### E2E тест

Нам нужно будет сохранить копию наших `.env` прямо в директории с e2e-тестом, так как он будет запускаться из директории вызова. 

Для этого скопируем наш актуальный `.env` в `/cmd` директорию, где у нас лежит `main.go`

Обновим gitignore, чтобы он 

`.gitignore`
```
/postgres-data
/**/.env
```

Далее опишем первый тест на попытку сформировать успешную авторизацию

`cmd / auth_test.go`
```Go
package main

import (
	"bytes"
	"encoding/json"
	"io"
	"net/http"
	"net/http/httptest"
	"os"
	"testing"

	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/internal/user"

	"github.com/joho/godotenv"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func TestLoginSuccess(t *testing.T) {
	// поднимаем тестовый сервер
	ts := httptest.NewServer(App())
	// закрываем его в конце выполнения стека
	defer ts.Close()

	// собираем запрос для отправки на сервер
	data, _ := json.Marshal(&auth.LoginRequest{
		Email:    "a2@a.ru",
		Password: "1",
	})

	// и отправляем его на тестовый сервер 
	res, err := http.Post(ts.URL+"/auth/login", "application/json", bytes.NewReader(data))
	
	// если ошибка, то тест падает
	if err != nil {
		t.Fatal(err)
	}
	
	// если пользователь не авторизвался, то 
	if res.StatusCode != 200 {
		t.Fatalf("Expected %d got %d", 200, res.StatusCode)
	}
}
```

#### Отрицательный тест

Далее нам нужно доработать тест успешной авторизации и провальной авторизации. 

`cmd / auth_test.go`
```Go
func TestLoginSuccess(t *testing.T) {
	ts := httptest.NewServer(App())
	defer ts.Close()

	data, _ := json.Marshal(&auth.LoginRequest{
		Email:    "a2@a.ru",
		Password: "1",
	})

	res, err := http.Post(ts.URL+"/auth/login", "application/json", bytes.NewReader(data))
	if err != nil {
		t.Fatal(err)
	}
	if res.StatusCode != 200 {
		t.Fatalf("Expected %d got %d", 200, res.StatusCode)
	}
	
	// читаем тело ответа
	body, err := io.ReadAll(res.Body)
	if err != nil {
		t.Fatal(err)
	}
	
	// запишем данные ответа на запрос логина пользователя
	var resData auth.LoginResponse
	// расшифруем ответ от сервера в структуру
	err = json.Unmarshal(body, &resData)
	// если не вышло, то выплюнем ошибку
	if err != nil {
		t.Fatal(err)
	}
	// если токена нет, то так же выведем ошибку
	if resData.Token == "" {
		t.Fatal("Token empty")
	}
}

// фейл логина
func TestLoginFail(t *testing.T) {
	ts := httptest.NewServer(App())
	defer ts.Close()

	data, _ := json.Marshal(&auth.LoginRequest{
		Email:    "a2@a.ru",
		Password: "2",
	})

	res, err := http.Post(ts.URL+"/auth/login", "application/json", bytes.NewReader(data))
	if err != nil {
		t.Fatal(err)
	}
	
	// если мы получили ошибку по почте не 401, то тест упал
	if res.StatusCode != 401 {
		t.Fatalf("Expected %d got %d", 401, res.StatusCode)
	}
}
```

### Подготовка тестового окружения

Сначала создадим ещё одну тестовую БД, чтобы выполнять на ней тесты. 

```SQL
CREATE DATABASE link_test;
```

И обновим креды для подключения к тестовой базе 

`cmd / .env`
```
DSN="host=localhost user=postgres password=my_pass dbname=link_test port=5434 sslmode=disable"
```

Далее нам нужно будет добавить в код тест для инициализации БД

`cmd / auth_test.go`
```Go
func initDb() *gorm.DB {
	err := godotenv.Load(".env")
	if err != nil {
		panic(err)
	}
	db, err := gorm.Open(postgres.Open(os.Getenv("DSN")), &gorm.Config{})
	if err != nil {
		panic(err)
	}
	return db
}

func TestLoginSuccess(t *testing.T) {
	// Prepare
	db := initDb()

	ts := httptest.NewServer(App())
	defer ts.Close()
```

>[!warning] Не стоит добавлять в код теста вызов автомиграции. 
>Тестовую базу стоит отдельно автомигрировать, так как мы можем вызывать прямо в коде наши ручные миграции (перенос полей и данных). 

### Предварительные данные

Добавим функцию для инициализации данных. Она будет сразу добавлять для теста запись, которая будет использоваться в течение выполнения операции. 

`cmd / auth_test.go`
```Go
// функция для установки предварительных данных в БД
func initData(db *gorm.DB) {
	db.Create(&user.User{
		Email:    "a2@a.ru",
		Password: "$2a$10$fOFzfotZx.uhK2BkJTy4AuVb6ejteFYEUkREKD/nBR6fZx4afcmYS",
		Name:     "Вася",
	})
}

func TestLoginSuccess(t *testing.T) {
	// Prepare
	db := initDb()
	initData(db) // применяем тестовые данные к БД
```

### Очистка данных

Далее нужно добавить автоочистку данных после выполнения тесткейса. 

`cmd / auth_test.go`
```Go
// функция для очистки данных
func removeData(db *gorm.DB) {
	// Unscoped превентит запись поля deleted_at и просто удаляет запись из БД
	db.Unscoped().
		Where("email = ?", "a2@a.ru").
		Delete(&user.User{})
}

func TestLoginSuccess(t *testing.T) {
	// Prepare
	db := initDb()
	initData(db)

	// ...
	
	// очищаем данные
	removeData(db)
}

func TestLoginFail(t *testing.T) {
	db := initDb()
	initData(db)
	ts := httptest.NewServer(App())
	defer ts.Close()

	if res.StatusCode != 401 {
		t.Fatalf("Expected %d got %d", 401, res.StatusCode)
	}
	
	// очищаем данные
	removeData(db)
}
```

### Unit тесты

Unit-тесты хорошо подходят для тестирования чистых функций, которые не имеют side-effects. Конкретно большая часть функций из `pkg` должна подходить под этот критерий отлично для тестирования. 

`pkg / jwt / jwt_test.go` 
```Go
package jwt_test

import (
	"testing"

	"ZeiZel/gomple/pkg/jwt"
)

// создание JWT
func TestJWTCreate(t *testing.T) {
	const email = "a@a.ru"
	
	// инициализация JWT сервиса по секрету из .env
	jwtService := jwt.NewJWT("/2+XnmJGz1j3ehIVI/5P9kl+CghrE3DcS7rnT+qar5w=")
	
	// записываем по структуре payload токена данные почты в него
	token, err := jwtService.Create(jwt.JWTData{
		Email: email,
	})
	if err != nil {
		t.Fatal(err)
	}
	
	// парсим полученный токен с почтой обратно
	isValid, data := jwtService.Parse(token)
	// почта должна парситься в структуру
	if !isValid {
		t.Fatal("Token is invalid")
	}
	// проверяем, что распаршенная почта совпадает с целевой
	if data.Email != email {
		t.Fatalf("Email %s not equal %s", data.Email, email)
	}
}
```

### Mock данных

Далее нам нужно протестировать метод `Register` из сервиса авторизации. Тут мы сталкиваемся с проблемой, что для его работы, нам нужно будет поднять `UserRepository` и саму БД, в которой будем хранить данные. 

Для выхода из этой ситуации, мы можем использовать два разных подхода: 

1. Мокать данные в БД
2. Мокать сами данные

Сейчас мы попробуем замокать сами данные. Однако встретимся с такой проблемой, что мы явно завязаны на реализации, а не на интерфейсе. Нам нужно в сервисе авторизации отвязаться от реализации `UserRepository` и заменить его на абстрактный интерфейс. 

Создадим интерфейс репозитория пользователя: 

`pkg / di / interfaces.go`
```Go
package di

import "ZeiZel/gomple/internal/user"

type IStatRepository interface {
	AddClick(linkId uint)
}

type IUserRepository interface {
	Create(user *user.User) (*user.User, error)
	FindByEmail(email string) (*user.User, error)
}
```

Далее имплементируем этот DI интерфейс в `AuthService` 

`internal / auth / service.go`
```Go
type AuthService struct {
	UserRepository di.IUserRepository
}

func NewAuthService(userRepository di.IUserRepository) *AuthService {
	return &AuthService{UserRepository: userRepository}
}
```

И теперь в самом тесте мы не будем зависеть от реального `UserRepository` и можем использовать наш кастомный 

`internal / auth / service_test.go`
```Go
package auth_test

import (
	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/internal/user"
	"testing"
)

// мок репозитория пользователя
type MockUserRepository struct{}

// моковое создание репозитория пользователя
func (repo *MockUserRepository) Create(u *user.User) (*user.User, error) {
	// которое сразу будет возвращать пользователя
	return &user.User{
		Email: "a@a.ru",
	}, nil
}

// моковый поиск по почте
func (repo *MockUserRepository) FindByEmail(email string) (*user.User, error) {
	return nil, nil
}

// проверка регистрации
func TestRegisterSuccess(t *testing.T) {
	const initialEmail = "a@a.ru"
	
	// теперь мы можем инициализировать сервис авторизации за счёт мокового репозитория пользователя
	authService := auth.NewAuthService(&MockUserRepository{})
	
	email, err := authService.Register(initialEmail, "1", "Вася")
	if err != nil {
		t.Fatal(err)
	}
	if email != initialEmail {
		t.Fatalf("Email %s do not math %s", email, initialEmail)
	}
}
```

### Mock базы

Mock БД - это подход, который позволяет нам проверить интеграцию между несколькими функциями без поднятия тяжеловесной реальной базы. 

С помощью пакета `DATA-DOG/go-sqlmock` можно поднять моковую базу данных. 

`internal / auth / handler_test.go`
```Go
package auth_test

import (
	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/internal/user"
	"ZeiZel/gomple/pkg/db"

	"github.com/DATA-DOG/go-sqlmock"
	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

func TestLoginSuccess(t *testing.T) {
	// мокаем базу и на выходе получаем строку подключения, моки и ошибку
	database, mock, err := sqlmock.New()
	
	// если моковая БД не смогла подняться, то нужно вывести ошибку
	if err != nil {
		t.Fatal("Failed init mock db")
		return
	}
	
	// GORM подключаем к моковой БД
	gormDb, err := gorm.Open(postgres.New(postgres.Config{
		Conn: database,
	}))
	
	if err != nil {
		t.Fatal("Failed init gorm")
		return
	}
	
	// в репозиторий прокинем GORM с подключением к моковой БД
	userRepo := user.NewUserRepository(&db.Db{
		DB: gormDb,
	})
	
	// поднимаем хэндлер и проверяем его работу
	handler := auth.AuthHandler{
		// добавляем сразу сервис конфигурации
		Config: &configs.Config{
			Auth: configs.AuthConfig{
				Secret: "secret",
			},
		},
		// и прокидываем сервис авторизации
		AuthService: auth.NewAuthService(userRepo),
	}
}
```

### HTTPTest

Далее нужно протестировать отправку запроса на Login пользователя. Запрос будет полностью построен в рамках теста и отправлен без запущенного сервера. 

`internal / auth / handler_test.go`
```Go
package auth_test

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"ZeiZel/gomple/configs"
	"ZeiZel/gomple/internal/auth"
	"ZeiZel/gomple/internal/user"
	"ZeiZel/gomple/pkg/db"

	"github.com/DATA-DOG/go-sqlmock"

	"gorm.io/driver/postgres"
	"gorm.io/gorm"
)

// вынесем повторяющуюся логику создания хэндлера авторизации в общий bootstrap
func bootstrap() (*auth.AuthHandler, sqlmock.Sqlmock, error) {
	database, mock, err := sqlmock.New()
	if err != nil {
		return nil, nil, err
	}
	
	gormDb, err := gorm.Open(postgres.New(postgres.Config{
		Conn: database,
	}))
	if err != nil {
		return nil, nil, err
	}
	
	userRepo := user.NewUserRepository(&db.Db{
		DB: gormDb,
	})
	
	handler := auth.AuthHandler{
		Config: &configs.Config{
			Auth: configs.AuthConfig{
				Secret: "secret",
			},
		},
		AuthService: auth.NewAuthService(userRepo),
	}
	
	return &handler, mock, nil
}

func TestLoginSuccess(t *testing.T) {
	// получаем хэндлер 
	handler, _, err := bootstrap()
	if err != nil {
		t.Fatal(err)
		return
	}
	
	// собираем данные для отправки авторизации
	data, _ := json.Marshal(&auth.LoginRequest{
		Email:    "a2@a.ru",
		Password: "1",
	})
	
	// создаём ридер и врайтер для запроса
	reader := bytes.NewReader(data)
	w := httptest.NewRecorder()
	// создаём факт запроса
	req := httptest.NewRequest(http.MethodPost, "/auth/login", reader)
	
	// далее вызываем Login() и получаем метод запроса
	// в результат мы сразу передаём 
	handler.Login()(w, req)
	
	// либо можно статус стянуть из полного пути w.Result().StatusCode
	if w.Code != http.StatusOK {
		t.Errorf("got %d, expected %d", w.Code, 200)
	}
}
```

### Mock запросов

Далее нам нужно реализовать имитацию возврата данных из БД, чтобы наш тест для проверки авторизации начал работать. 

Для этого нам нужно добавить представление нашей таблицы в качестве моков и занести нужные данные в эти строки. 

`internal / auth / handler_test.go`
```Go
func TestLoginHandlerSuccess(t *testing.T) {
	handler, mock, err := bootstrap()
	
	// добавляем новую строку в моковую БД с данными по пользователю
	rows := sqlmock.
		// описываем типы в мапе строки
		NewRows([]string{"email", "password"}).
		// добавляем данные по строке
		AddRow("a2@a.ru", "$2a$10$fOFzfotZx.uhK2BkJTy4AuVb6ejteFYEUkREKD/nBR6fZx4afcmYS")
	
	// далее мы должны Точно указать в ExpectQuery, что при обращении к моковой базе с определённой строкой запроса (у нас просто любой "SELECT ...")
	// мы должны вернуть rows, которые передали в WillReturnRows
	// то есть при вызове любого SELECT к моковой БД, мы должны вернуть наши rows
	mock.ExpectQuery("SELECT").WillReturnRows(rows)
	
	// в конце проверяем накопленные ошибки по операциям над базой
	if err != nil {
		t.Fatal(err)
		return
	}
	
	data, _ := json.Marshal(&auth.LoginRequest{
		Email:    "a2@a.ru",
		Password: "1",
	})
	reader := bytes.NewReader(data)
	w := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/auth/login", reader)
	handler.Login()(w, req)
	if w.Code != http.StatusOK {
		t.Errorf("got %d, expected %d", w.Code, 200)
	}
}
```

Теперь тест успешно проходит

```
[6.006ms] [rows:0] SELECT * FROM "users" WHERE email = 'a2@a.ru' AND "users"."deleted_at" IS NULL ORDER BY "users"."id" LIMIT 1
=== RUN   TestLoginHandlerSuccess
--- PASS: TestLoginHandlerSuccess (0.90s)
```

#### Тест регистрации

Далее нужно реализовать тест регистрации. 

Тут нам уже нужна операция изменения в БД, поэтому нам из моков нужно будет взять `ExpectBegin` для старта мутирующей транзакции и `ExpectCommit` для её подтверждения. 

`internal / auth / handler_test.go`
```Go
func TestRegisterHandlerSuccess(t *testing.T) {
	handler, mock, err := bootstrap()
	// добавляется поле имени
	rows := sqlmock.NewRows([]string{"email", "password", "name"})
	mock.ExpectQuery("SELECT").WillReturnRows(rows)
	
	// операция создания нового id записи: 
	
	// начинаем транзакцию
	mock.ExpectBegin()
	// выполняем
	mock.ExpectQuery("INSERT").WillReturnRows(sqlmock.NewRows([]string{"id"}).AddRow(1))
	// коммитим
	mock.ExpectCommit()
	
	if err != nil {
		t.Fatal(err)
		return
	}
	data, _ := json.Marshal(&auth.RegisterRequest{
		Email:    "a2@a.ru",
		Password: "1",
		Name:     "Вася",
	})
	reader := bytes.NewReader(data)
	w := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/auth/register", reader)
	handler.Register()(w, req)
	
	// проверям статус создания 201
	if w.Code != http.StatusCreated {
		t.Errorf("got %d, expected %d", w.Code, http.StatusCreated)
	}
}
```

### Отладка тестов

Когда мы не понимаем, в чём проблема и почему наш код не работает, нам нужно перейти в дебаг, который позволит шаг за шагом найти корневую причину бага. 

![](../../_png/Pasted%20image%2020260808180605.png)

### Финал проекта

Закрываем обновление и удаление ссылок под авторизацию. 

`main.go`
```Go
func NewLinkHandler(router *http.ServeMux, deps LinkHandlerDeps) {
	handler := &LinkHandler{
		LinkRepository: deps.LinkRepository,
		EventBus:       deps.EventBus,
	}
	router.Handle("POST /link", middleware.IsAuthed(handler.Create(), deps.Config))
	
	// 
	router.Handle("PATCH /link/{id}", middleware.IsAuthed(handler.Update(), deps.Config))
	
	// 
	router.Handle("DELETE /link/{id}", middleware.IsAuthed(handler.Delete(), deps.Config))
	router.HandleFunc("GET /{hash}", handler.GoTo())
	router.Handle("GET /link", middleware.IsAuthed(handler.GetAll(), deps.Config))
}
```



---
# Глубокий Go  

### Основные типы данных 




### Массивы и срезы 
### Строки 
### Словари 
### Функции 
### Структуры данных 
### Интерфейсы 
### Обработка ошибок 
### Дженерики и рефлексия 
### Аллокатор 
### Сборщик мусора 
### Планировщик и горутины 
### Примитивы синхронизации 
### Каналы 
### Контексты 





---

# Профилирование в Go

### Определение и мотивация профилирования 

Профилирование - это динамический сбор метрик ПО. Это сбор данных в реальном времени на подобии: потребления ЦПУ, ОЗУ. 

![](../../_png/Pasted%20image%2020260919163546.png)

- Выявление узких мест и увеличение масштабируемости
  Основной мотивацией для профилирования у нас является ускорение работы приложения. Скорость работы нашей системы меряется по самому слабому звену, поэтому нужно подтягивать скорость всех систем, чтобы наш продукт не тормозил в целом. 
  ![](../../_png/Pasted%20image%2020260919163848.png)
- Повышение производительности, используя данные исполнения при компиляции
  Профилирование позволяет понять, какое приложение потребляет много ресурсов и как мы можем его ускорить. 
  ![](../../_png/Pasted%20image%2020260919163939.png)
- Утилизация ресурсов компонентов 
  Сам по себе Go runtime не знает частоту вызова разных функций. Поэтому профилировщик позволит собрать метрику самых частоиспользуемых блоков кода. Это позволит нам подсказать рантайму, что определённую функцию нам нужно в отдельных блоках заинлайнить, чтобы исполнять её быстрее. 
  ![](../../_png/Pasted%20image%2020260919164018.png)
- Регрессионное тестирование 
  ![](../../_png/Pasted%20image%2020260919164034.png)

### Виды профилировщиков 

#### Инструментация (structed, tracing) 

Это профилировщики, которые меняют код приложения 

1. ﻿﻿﻿Ручная инструментация - например, глобальная мапа в коде, которая считает количество вызовов определённой функции 
2. ﻿﻿﻿Source инструментация - при компиляции на уровне ликсем меняет код приложения 
3. ﻿﻿﻿Intermediate инструментация - модифицирует код приложения на уровне assembly 
4. ﻿﻿﻿Binary инструментация - модифицирует уже готовый бинарник и интегрирует нужные инструкции 
5. ﻿﻿﻿Runtime instrumentation (hypervisor, simulator, interpreter) - например, JVM, который может при исполнении зашить любые счётчики 

```Go
<-ctx.Done()                                                                   // data [65]++
shutdownCt, cancel:= context.WithTimeout(context.Background(), time.Minute()) // data [66]++
defer cancel()                                                                 // data [67]++
```

| Плюсы                                      | Минусы                                                                               |
| ------------------------------------------ | ------------------------------------------------------------------------------------ |
| Позволяет получить наиболее точную картину | Из-за агрессивной модификации исходной программы сильно влияет на производительность |

### Сэмплирование 

Раз в определённое время будет происходить снепшот состояния приложения. 

- В отдельный момент времени мы получаем ивент A, B, C 
- В другой мы получим только ивент А 
- На следующий снепшот мы не получим ни одного рабочего ивента 

![](../../_png/Pasted%20image%2020260919165107.png)

Если нам везёт, то мы получаем на каждом сэмпле реальную картину. 

![](../../_png/Pasted%20image%2020260919165208.png)

Но так же мы можем не попадать в реальный код в промежутках времени и ничего не будет отображаться на сэмплах, а сам код между ними будет реально происходить. 

![](../../_png/Pasted%20image%2020260919165211.png)

| Плюсы                          | Минусы                                                                    |
| ------------------------------ | ------------------------------------------------------------------------- |
| Имеет малые накладные расходы  | В зависимости от настройки может показывать нерепрезентативные результаты |

>[!success] Обычно прибегают к этому подходу, так как он самый дешёвый и имеет достаточный уровень отображения ситуации 

### Архитектура профилировщика Go 

Реализуется вызов сэмплирования за счёт сигналов ОС. Мы через неё вешаем тикер, который раз в 10 секунд отправляет сигнал SIGPROF. В го есть отдельный обработчик сигнала, который ловит его и запускает снепшотирование приложения. Логический процессор выполняет снэпшот текущей исполняемой горутины. После эти данные кладутся в lock-free очередь, из которой отдельная горутина собирает данные и кладёт в результирующую очередь. 

Типы профилировщиков: 

- cpu - потребление процессорных мощностей 
- allocs/heap - профилировщик по памяти 
- trace - оптимизация GC 
- block/mutex - позволяет отпрофилировать блокировки данных, но не помогает с deadlock'ами 
- goroutine - можно явно взять состояние каждой горутины 

![](../../_png/Pasted%20image%2020260919165822.png)

Данные профилировщика - это protobuf 

![](../../_png/Pasted%20image%2020260919165937.png)

Длительность выполнения каждой операции в рамках realtime исполнения мы можем взглянуть на проекции каждого из профилировщиков. 

![](../../_png/Pasted%20image%2020260919165946.png)

### Интерфейс pprof 

Не рекомендуется собирать профили с помощью пакета `runtime` - это legacy. 

```Go
runtime.GoroutineProfile()
runtime.MutexProfile() 
runtime.MemProfile()
runtime.EPUPpofile() // deprecated 
```

Для сборки локального профиля, нужно использовать `pprof`. 

```Go
err = pprof.Lookup("heap").WriteTo(f, 0)
err = pprof.WriteHeapProfile(f)

err = pprof.StartCPUProfile(f)
defer pprof.StopCPUProfile()
```

Можно описать профили для профилирования отдельными функциями 

```Go
func lockProfiles () {
	profiles.mu.Lock()

	if profiles.m == nil {
		// Initial built-in profiles.
		profiles.m = map[string]*Profile{ 
			"goroutine": goroutineProfile, 
			"threadcreate": threadcreateProfile,
			"heap": heapProfile, 
			"allocs": allocsProfile,
			"block": blockProfile,
			"mutex": mutexProfile,
		}
}
```

Так же мы можем на лету снимать профили нашего приложения через отдельные эндпоинты. Это очень удобно, чтобы облачный монитор мог в любой момент времени собрать данные по профилям и вернуть их в централизованную систему сбора. 

```Go
func registerProfilerEndpoints(mux *http.ServeMux) { 
	mux.HandleFunc("/debug/pprof/", pprof.Index)
	mux.HandLeFunc("/debug/pprof/cmdline", pprof.Cmdline)
	mux.HandleFunc ("/debug/pprof/profile", pprof.Profile)
	mux.HandleFunc("/debug/pprof/symbol", pprof.Symbol)
	mux.HandleFunc("/debug/pprof/trace", pprof.Trace)
	
	mux.Handle("/debug/pprof/block", pprof. Handler("block")) 
	mux.Handle("/debug/pprof/heap", pprof.Handler("heap")) 
	mux.Handle("/debug/pprof/allocs", pprof.Handler("allocs"))
	mux.Handle("/debug/pprof/goroutine", pprof.Handler("goroutine")) 
	mux.Handle("/debug/pprof/threadcreate", pprof.Handler("goroutine"))
}
```

#### Profile Rate 

Из-за некоторых накладных расходов некоторые профили по умолчанию отключены. [Malloc каждые 512 килобайт](https://github.com/golang/go/blob/c96939fbed3d60159dc81ee9ad591de8cfd41168/src/runtime/malloc.go#L1583) в дефолте собирает профиль. 

```Go
runtime.SetBlockProfileRate (1)
runtime.SetMutexProfileFraction(1)
runtime.SetCPUProfileRate(1)
// это позволит записывать каждую аллокацию приложения 
runtime.MemProfileRate = 1
```

```Go
if rate := MemProfileRate; rate › 0 {
	// Note cache c only valid while m acquired; see #47302
	//
	// N.B. Use the full size because that matches how the GC
	// will update the mem profile on the "free" side.
	
	if rate != 1 && fullSize < c.nextSample {
		c.nextSample -= fullSize
	} else {
		profilealloc(mp, x, fullSize)
	｝
｝

mp.mallocing = 0
releasem(mp)
```

#### Использование профилировщика 

`pprof` имеет полноценный интерфейс для отслеживания профиля приложения. Поднимаем мы его через `go tool`, где используем `pprof` и передаём порт с протоколом `-http :8081`, где он будет запущен. 

Здесь происходит вызов профилировщика по пути запущенного профилировщика в самом приложении. 

`PPROF_THPDIR` позволяет задать кастомный путь для логов. 

- Для профилирования CPU нужно указывать время продолжительности профилирования 
- Для профилирования памяти можно не использовать время 
- Для профилирования трейсов, нужно делать явные курлсы с данными 

`Makefile`
```makefile
# --- Profiling --- 

.PHONY: cpuprof 

cpuprot:
	(PPROF_THPDIR=${PPROFDIR} go tool pprof -http :8081 -seconds 20 http://127.8.0.1:8080/debug/pprof/profile)

PHONY: memprof 

nemprot:
	(PPROF_THPDIR=${PPROFDIR} go tool pprof -http :8081 http://127.0.0.1:8080/debug/pprof/heap)

.PHONY: traceprof 

traceprof:
	curt http://Localhost:8080/debug/pprof/trace\?seconds\=20 -o trace.out
```

После вывода профиля, мы можем легко прочитать через утилиту профилировщика все данные, что есть в нём. 

```bash
$ go tool pprof pprof.__6348go_build_card_shielder_go.samples.cpu.001.pb.gz

File: ___6348go_build_card_shielder_go
Type: cpu
Time: Sep 21, 2024 at 12:42pm (MSK)
Duration: 20.13s, Total samples = 7.64s (37.96%)
Entering interactive mode (type "help" for commands, "o" for options) (pprof)
```

Команда `top` выводит топ функций по потреблению ресурсов того профиля, который мы снимаем. 

![](../../_png/Pasted%20image%2020260923182816.png)

Flat - это потребление вызова функции без дочерних вызовов  
Cummulative - это потребление вызова функции вместе с потреблением дочерних вызовов 

- `flat=root` 
- `cum=root+f1+f2+f3`

```Go
func root() {
	f1()
	f2()
	f3()
}

func f1() {} 

func f2() {} 

func f3() {} 
```

Можно вывести обрезанный топ по количество и нужному столбцу основному - `cum` 

![](../../_png/Pasted%20image%2020260923183733.png)

Мы можем вызвать отдельно пики по нужной нам функции. Например, проверить `Fibbonaci` на потребление памяти. Она позволяет пройтись нам по дереву вызовов этой функции и найти узкое место, которое тормозит выполнение кода. 

![](../../_png/Pasted%20image%2020260923183919.png)

Так же у нас есть возможность дизассемблировать нашу функцию, чтобы увидеть места, которые можно оптимизировать на более глубоком уровне 

![](../../_png/Pasted%20image%2020260923183842.png)

Дерево вызовов 

![](../../_png/Pasted%20image%2020260923183902.png)

И веб версия. Она открывается командой профилировщика `web` или при вызове в команде ключа `-http :8081`

Вершины: 

- Цветные - отображение cummulative 
- Размер - отображение flat 

Цвета: 

- красный - большие cum и flat
- серый - малое потребление ресурсов 
- зелёный - сравнение двух разных профилей 

Рёбра: 

- цвет и размер - показывает ресурсы на пути вызова 
- пунктир - пропуск вершин (wrapper, interceptors) 

![](../../_png/Pasted%20image%2020260923183817.png)

Чтобы отобразить существующий бандл с данными по профилировщику: 

```bash
go tool pprof -http :8081 ./pprof.__5990go_build_card_shielder_go.samples.cpu.001.pb.gz
```

Так же веб профилировщик имеет удобный flamegraph. 

Наш профилировщик делает сэмплы. Каждый сэмпл хранит в себе информацию о функции, которую он вызывал в определённый момент времени. FG показывает в каком количестве семплов присутствует определённая функция. 

По оси X отображается количество сэмплов, которое занимает функция. По оси Y отображается последовательность вызовов функций. 

Когда мы уже знаем, где находится проблема, мы можем уточнить информацию по проблемной функции. Вполне возможно, что именно дочерний вызов функции и задерживает работу отдельной функции. 

![](../../_png/Pasted%20image%2020260924074141.png)

### CPU Profiling 

Поднимем небольшой сервер, который откроет роут профилировщика и одно действие на `/v1/action`

```Go
const addr = "0.0.0.0:8080" 

func main () {
	ctx, cancel := signal.NotifyContext(context.Background(), syscall.SIGTERM, syscall.SIGINT) 
	defer cancel() 

	logger:= slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: slog. LevelDebug,
	}))

	s := &server{
		Logger: Logger,
	}

	mux := http.NewServeMux()
	mux.HandLeFunc("POST /v1/action", s.endPoint) 
	mux.HandLeFunc("/debug/pprof/profile", pprof.Profile) 

	server:= &http.Server{ 
		Addr: addr,
		Handler: mux,
	}
	
	go func() {
		defer cancel()
		if err := server.ListenAndServe(); err != nil {
			logger.LogAttrs(
				ctx,
				slog.LevelError,
				"server serve error", 
				slog.Any("error"),
			)
	}() 
	
	<-ctx.Done()
	shutdownCt, cancel := context. WithTimeout(context.Background), time Minute)
	defer cancel()

	err := server.Shutdown(shutdownCtx) 

	if err != nil {
		logger.LogAttrs(
			ctx,
			slog.LevelError,
			"server shutdown error", 
			slog.Any("error"),
		)
		return
	}
}

type server struct {
	logger *slog.Logger
}


func (s *server) endPoint(w http.ResponseWriter, r *http.Request) { 
	s.Logger.Info("request")

	f1()
	f2()
	f3()
	f4()
	f5()

	w.WriteHeader (http.StatusOK)
}

//go:noinline
func f1() int {
	a := 0

	for range 1_000_000 {
		a++
	}

	return a
}
// f1..f5 такие же

//go:noinline
func f3() int {
	a := 0
	
	if rand.N(100) == 3 {
		for range int(10e8) {
			a++ 
		}
	}

	for range 1_000_000 {
		a++
	}

	return a
}
```

Для профилирования, похожего на реальное, нужно подтянуть нагрузочные тесты. Для этого подойдёт Pandora на Go, которая сделана на базе Yandex Tanker. 

`pandora.yml`
```YAML
pools:
	- id: HTTP pool
	  gun:
		type: http
		target: 127.0.0.1:8080
	  ammo:
		type: raw
		chosencases: [ "action" ]
		file: ./ammo.txt
	  result: 
		type: Rhout 
		destination: /phout.Log
	  rps: # количество запросов в секунду 
		  type: line 
		  from: 5
		  to: 7
		  duration: 60s
	  startup: # количество тредов, генерирующих нагрузку 
		  type: once
		  times: 7
```

> Чтобы стартовать профилировщик, нужно: 
> 1. Сначала запустить приложение 
> 2. Запустить нагрузочный тест 
> 3. Запустить профилировщик (параллельно с нагрузчиком)

После запуска профилировщика на генераторе нагрузки, мы поучили явную карту нагрузки и подтвердили свою гипотезу - f3 занимает больше всего времени выполнения среди всех функций. 

![](../../_png/Pasted%20image%2020260924083447.png)




![](../../_png/Pasted%20image%2020260924075015.png)

#### ALLOCS/HEAP PROFILING

Профилировщик по памяти. 

- alloc - даст профиль со старта работы приложения 
	- alloc_objects/count и ﻿﻿alloc_space/bytes 
	- Позволяет подтвердить утечку памяти (например, горутина со старта приложения поднята и постоянно расширяет какой-то слайс) 
- inuse - показывает профиль с последней сборки мусора 
	- ﻿﻿inuse_objects/count и ﻿﻿inuse_space/bytes 
	- Позволяет подтвердить burst нагрузки после определённой операции 

- alloc_* - профиль, начиная со старта процесса 
- inuse_* - профиль, начиная с последней сборки мусора 

![](../../_png/Pasted%20image%2020260924075029.png)

### Block_mutex profiling 

Mutex - показывает, кто держал блокировку 
Block - кто ждал блокировку 

![](../../_png/Pasted%20image%2020260924075100.png)

#### Mutex 

Тут ровно тот же самый сервер, но ему добавлена mutex блокировка. Тут у нас запись блокируется на 10 миллисекунд, а чтение на все 200 - эмуляция большого количества читателей. 

> `SetMutexProfileFraction` = 1 - это тестовый рейт. Он говорит о том, что мы собираем все блокировки. Это сильно бьёт по перфомансу приложения. Не стоит так делать.  

```Go
func main() {
	// ... 
	
	s := &server{
		Logger: Logger, 
		mx: new(sync.Mutex),
		data: make (map[stringlint),
	}
	
	mux := http.NewServeMux() 
	mux.HandLeFunc("POST /v1/action", s.endPoint) 
	runtime.SetMutexProfileFraction(rate: 1) 
	mux.HandLe("/debug/pprof/mutex", pprof.Handler("mutex")) 

	// ... 
}

func (s *server) endPoint(w http.ResponseWriter, r *http.Request) { 
	s.logger.Info("request")

	s.writeF1()
	s.writeF2()
	s.readF3()
	s.writeF4()
	s.writeF5()

	w. WriteHeader(http. StatusOK)
}

func (s *server) writeF1 { 
	s.mx.Lock()
	defer s.mx.UnLock()
	time.Sleep(time.Millisecond * 10)

	s.data["writeF1"]++
}

func (s *server) readF3() int { 
	s.mx.Lock()
	defer s.mx.UnLock()

	time.Sleep(time.Millisecond * 200)
	return s.data["readF3"]
}
```

После запуска профиля, у нас появилась ожидаемая картина. Есть несколько 

![](../../_png/Pasted%20image%2020260924085816.png)

И чтобы оптимизировать этот вариант, мы можем воспользоваться `RWMutex`. В ситуации, когда у нас много читателей и мало писателей, достаточно будет блокировать не полностью значение, а только его чтение. 

```Go
func main() {
	//...
	
	s := &server{
		Logger: Logger, 
		mx: new(sync.RWMutex),
		data: make (map[stringlint),
	}

	//...
}

func (s *server) readF3() int { 
	s.mx.RLock()
	defer s.mx.RUnLock()

	time.Sleep(time.Millisecond * 200)
	return s.data["readF3"]
}
```

И теперь мы получили более внятное дерево. По ощущениям оно сильно лучше, чем было, но чтобы понять точно, нужно сравнить со старым профилем. 

![](../../_png/Pasted%20image%2020260924090714.png)

Для запуска сравнения, нужно передать флаг `-base` и передать то, что было и то, что стало 

```bash
go tool pprof -base ./pprof.__1go_build_mx_cmd_app_mx.contentions.delay.001.pb.gz ./pprof.___go_build_m_cd_app_rwx.contentions.delay.001.pb.gz
```

![](../../_png/Pasted%20image%2020260924090935.png)

#### Block 

Далее реализуем блокировки выполнения кода за счёт ожидания таймаутами. 

```Go
func main() {
	//...
	
	s := &server{
		Logger: Logger, 
	}

	//...
	
	runtime.SetBLockProfileRate(1)
	mux.Handle("/debug/pprof/block", pprof.Handler("block"))

	//...
}

func (s *server) endPoint(w http.ResponseWriter, r *http.Request) { 
	s.Logger.Info("request")

	s.f1()
	s.f2()
	s.f3()
	s.f4()
	s.f5()

	w.WriteHeader (http.StatusOK)
}

//go:noinline
func (s *server) f1() int {
	select {
	case <-time.Tick(time.Millisecond * 10):
		return
	}
}

//... 

//go:noinline
func (s *server) f3() int {
	select {
	case <-time. Tick(time.Millisecond * 200):
		return
	}
}

//... 
```

И, как это и ожидалось, блок в той самой функции оказался самым большим среди всех существующих. 

![](../../_png/Pasted%20image%2020260924180518.png)

### Threadcreate Profile 

В го операция N может маппиться на thread OS. Это происходит, если в CGO операция долго исполняется, то она попадает в этот лишний созданный thread. 

Был частично сломан тем, что у него некорректно создаются дампы памяти с 2014 года. Используется очень редко для отладки создания большого количества потоков ОС. 

### Trace profiling 

Данный график нам позволяет проследить, где у нас происходит замедление за счёт запуска GC и где приложение встаёт 

![](../../_png/Pasted%20image%2020260924075210.png)

Тут можно подробно проверить информацию за определённый поток 

![](../../_png/Pasted%20image%2020260924075222.png)

Так же на нём же есть отображение запусков GC и сколько времени от runtime он отъедает  

![](../../_png/Pasted%20image%2020260924075245.png)

#### Goroutine Profiling 

Профилировщик горутины, который отображает: 

- Статус горутины (idle, runnable, running, syscall, waiting, dead, copystack, peempted) - её состояние (идёт, ожидает, системные вызовы и так далее) 
- ﻿﻿Wait reason (IO wait, chan receive, select, trace reader, debug call, finalizer wait and etc.) - причина ожидания 
- ﻿﻿Wait since - сколько долго ждёт 
- ﻿﻿Stack trace 
- ﻿﻿GoPC
- ﻿﻿Lockedm

Есть возможность подробно проверить работу в runtime 

![](../../_png/Pasted%20image%2020260924075303.png)

Вся информация из разных источников: 

![](../../_png/Pasted%20image%2020260924075421.png)

Будем использовать старый сервер из прошлого урока, но заменим тело функции `endPoint` 

```Go
type server struct { 
	Logger *slog.Logger 
	pool sync.Pool 
}

func main() {
	//...

	s := &server{
		Logger: logger, 
		pool: &sync.Pooll{
			New: func() any {
				return make([]byte, 1<<20)
			}
		｝
	}

	debug.SetGCPercent(100)

	mux := http.NewServeMux()
	mux.HandleFunc("POST /v1/action", s.endPoint)
	mux.HandleFunc("/debug/pprof/trace", pprof.Trace)
	
	//... 
}

func (s *server) endPoint(w http.ResponseWriter, r *http.Request) { 
	s.Logger.Info("request")

	buffer:= make([]byte, 1<<20)
	copy(buffer, "test")
	w.Write(buffer[:10])
	w.WriteHeader(http.StatusOK)
}
```

После открытия профилировщика, нам нужны будут в основном только первые две вкладки 

![](../../_png/Pasted%20image%2020260924183517.png)

У GC есть лимиты в зависимости от количество собранного за прошлые разы байт данных и в рамках этих лимитов он делает проходку очистки по таймалйну профилирования нагрузки на треды. 

![](../../_png/Pasted%20image%2020260924183656.png)

Если посмотреть чуть шире, то можно будет заметить, что у нас очень часто вызывается GC. Это происходит так как в нашем примере в методе `endPoint` каждый раз пересоздаётся буфер памяти, который каждый раз пропадает после выполнения этого метода. Он каждый раз перестаёт быть нужным. 

![](../../_png/Pasted%20image%2020260924183940.png)

Для исправления этой проблемы нам нужно использовать `sync.Pool`, который будет переиспользовать уже созданный буфер. 

Сейчас функция берёт буфер из `sync.Pool` и возвращает его после использования. Буферы переиспользуются между запросами, аллокаций почти нет, GC почти не нагружается. 

```Go
func (s *server) endPoint(w http.ResponseWriter, r *http.Request) {
	s.Logger.Info("request")

	bufPtr := s.pool.Get().(*[]byte)
	defer s.pool.Put(bufPtr)
	buf := *bufPtr

	n := copy(buf, "test")
	w.WriteHeader(http.StatusOK)
	w.Write(buf[:n])
}
```

### PGO 

Есть базовая оптимизация комплятора, которую назвают инлайнингом. При её вызове мы явно заинлайним определённую функцию. То есть её аргументы не будут передаваться на стек и перекладываться регистры. Если инлайнить функции, то бинарник будет расти, поэтому оптимизацию применяют не для всех функций. Это называется Profile-Guided Optimization. 

>[!tip] Такая оптимизация позволяет получить 5-7% повышения производительности частоиспользуемых функций. В целом, можно и до 14% иногда ускорить приложение. 

![](../../_png/Pasted%20image%2020260924075441.png)

Для подтягивания оптимизации, мы можем указать путь до файла через флаг `-pgo=profile.pb.gz`, а можем просто положить `default.pgo` рядом с `main.go` файлом. 

Старый профиль: 

![](../../_png/Pasted%20image%2020260924192716.png)

Новый профиль (inline): 

![](../../_png/Pasted%20image%2020260924192719.png)

И при сравнении pgo выходит такое ускорение: 

![](../../_png/Pasted%20image%2020260924192737.png)

>[!success] По-сути, это почти бесплатное ускорение. Мы снимаем профиль, прикладываем его при компиляции и получаем + к скорости. 

>[!warning] Хорошей практикой является частое снятие профиля, так как он часто будет меняться вместе с изменением кода. 

### Continuous profiling 

Зачастую в бигтехах автоматически собираются профили или собираются по кнопке + отдельно сравниваются друг с другом в удобном формате. 

![](../../_png/Pasted%20image%2020260924075807.png)

В коде часто используют автоматический Pyroscope, который сам снимает профили. 

```Go
func main () {
	pyroscope.Start(pyroscope.Config{
		ApplicationName: "simple.golang.app",
		ServerAddress: "http://localhost:4040",
		Logger: pyroscope.StandardLogger,
		ProfileTypes: []pyroscope.ProfileType{ 
			pyroscope.ProfileCPU, 
			pyroscope.ProfileAllocobjects, 
			pyroscope.ProfileAllocSpace,
			pyroscope.ProfileInuseObjects, 
			pyroscope.ProfileInuseSpace,
		}
	})
	
	// ... 
}
```

И далее в самом интерфейсе приложения уже отображается вся профайлинговая информация по приложению, по которой мы удалённо можем определить лики, нагрузку и процессы. 

![](../../_png/Pasted%20image%2020260924075508.png)

### Пример профилирования 

#### Сериализация 

Есть большая система, основанная на работе с ивентами, которая по структуре определяет само событие. Если обрабатывать ивент в JSON через стандартные `Marshal` инструменты, мы будем терять сильно в производительности, так как под капотом там работает рефлексия. Переход на статическое преобразование может ускорить код в несколько раз. На базе такой функции может появиться проблема с производительностью, так как тут происходит преобразование объекта через сериализацию. 

```Go
func ConvertThroughSerialization(src interface{}, dst interface{}) error {
	serialized, err := json.Marshal(src)

	if err != nil {
		return err
	｝
	
	err = json.Unmarshal(serialized, dst)
	
	if err != nil {
		return err
	｝
	
	return nil
｝
```

#### Передача данных по контексту 

Функция принимала значение из одного канала и клала результат в другой канал. Мы хотим перекинуть в другой канал тут данные, преобразовав через функцию эти данные. 
Тут проблема заключается в том, что отсутствует проверка закрытия канала при закрытии контекста на чтение. Тут будут виснуть горутины, так как они, иногда, даже не смогут записать значение в `out`. 

```Go
func transform[T, R any]( 
	ctx context.Context, 
	in <-chan T, 
	out chan‹- R, 
	f func(e T) R,
) {
	for {
		select {
		case <-ctx.Done(): 
		case v, ok := <-in:
			if !ok {
				return
			｝
			out <- f(v) // ??? 
		}
	}
｝
```

Чтобы решить проблему, нужно докинуть ещё один селект, который будет ожидать контекст с данными или пытаться записать данные 

```Go
func transform[T, R any]( 
	ctx context.Context, 
	in <-chan T, 
	out chan‹- R, 
	f func(e T) R,
) {
	for {
		select {
		case <-ctx.Done(): 
		case v, ok := <-in:
			if !ok {
				return
			｝
			
			select {
				case <-ctx.Done(): 
					return 
				case out <- f(v): // ok 
			}
			
		}
	}
｝
```



---
# Конкуррентность в Go 















