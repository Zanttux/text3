<!DOCTYPE html>
<html>
<body class="page">
<h1><?= htmlspecialchars($title) ?></h1>
<?php
declare(strict_types=1);
namespace App\Demo;

use InvalidArgumentException as Oops;

interface Shape { public function area(): float; }

final class Circle implements Shape {
    public function __construct(private readonly float $r = 1.0) {}
    public function area(): float { return M_PI * $this->r ** 2; }
}

function render(array $rows): string {
    $name = "world";
    $out = <<<HTML
        <ul>
          <li>Hello {$name} and $rows[0]</li>
        </ul>
        HTML;
    $raw = <<<'RAW'
        no $interpolation here
        RAW;
    foreach ($rows as $k => $v) {
        $out .= match (true) { $v > 3 => "big", default => 'small' } . PHP_EOL;
    }
    return $out ?: throw new Oops("empty");
}
?>
<p class="note">Plain <b>HTML</b> between tags</p>
<?php if (true): ?>
  <span>shown</span>
<?php endif; ?>
</body>
</html>
