# PHP on the Web: Requests and Forms

When PHP runs behind a web server, each request starts a fresh run of your script. PHP fills a few **superglobal** arrays with what the browser sent:

| Variable | Holds |
|---|---|
| `$_GET` | query-string parameters (`?page=2&q=tea`) |
| `$_POST` | fields of a submitted form |
| `$_SERVER` | request details: method, path, headers |
| `$_COOKIE` | cookies |
| `$_SESSION` | data you keep between requests (after `session_start()`) |
| `$_FILES` | uploaded files |

![A form submission arrives in $_POST](images/form.svg)

## A small form

```php
<?php // contact.php
$name = trim($_POST['name'] ?? '');
$errors = [];

if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    if ($name === '') {
        $errors[] = 'Please enter your name.';
    }
    if (!$errors) {
        // save it, then redirect so a refresh does not resubmit
        header('Location: /thanks.php');
        exit;
    }
}
?>
<form method="post">
  <input name="name" value="<?= htmlspecialchars($name) ?>">
  <button>Send</button>
  <?php foreach ($errors as $e): ?>
    <p class="error"><?= htmlspecialchars($e) ?></p>
  <?php endforeach; ?>
</form>
```

Run it with `php -S localhost:8000` in its folder and open `http://localhost:8000/contact.php`.

## Simulating a request

The superglobals are ordinary arrays, so you can see the same logic work from the command line:

```php run
<?php
$_SERVER['REQUEST_METHOD'] = 'GET';
$_GET = ['page' => '2', 'q' => 'green tea'];

$page = max(1, (int) ($_GET['page'] ?? 1));
$query = trim($_GET['q'] ?? '');
$perPage = 10;
$offset = ($page - 1) * $perPage;

echo "method: {$_SERVER['REQUEST_METHOD']}\n";
echo "search \"$query\", page $page, rows $offset to ", $offset + $perPage - 1, "\n";
echo "next page link: ?", http_build_query(['q' => $query, 'page' => $page + 1]), "\n";
```

```output
method: GET
search "green tea", page 2, rows 10 to 19
next page link: ?q=green+tea&page=3
```

`(int)` and `max` make sure a value like `?page=-5` or `?page=abc` cannot break the query.

## Escaping output

Anything that came from a user must be escaped before it goes into HTML, or a visitor can inject scripts into your page (cross-site scripting, XSS):

```php run
<?php
$comment = '<script>alert("hi")</script> & thanks!';
echo htmlspecialchars($comment, ENT_QUOTES, 'UTF-8'), "\n";
```

```output
&lt;script&gt;alert(&quot;hi&quot;)&lt;/script&gt; &amp; thanks!
```

## Sessions and cookies

`session_start()` gives each visitor a session ID (stored in a cookie) and a `$_SESSION` array that survives between requests. It is how logins and shopping carts work:

```php
<?php
session_start();
$_SESSION['cart'][] = 'tea';
echo count($_SESSION['cart']) . ' items in your cart';
```

## Frameworks

For real applications, a framework such as **Laravel** or **Symfony** handles routing, templates, validation, sessions and database access for you, and does the escaping by default.

```quiz
? Where do the fields of a POST form arrive?
- $_GET
* $_POST
- $_SERVER

? Why redirect after a successful POST?
* So refreshing the page does not submit the form again
- Browsers require it
- To clear $_SESSION

? What does htmlspecialchars protect against?
- SQL injection
* Cross-site scripting (user text being run as HTML or JavaScript)
- Slow pages
```
