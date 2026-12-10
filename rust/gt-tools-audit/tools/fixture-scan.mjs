// The dependency-scan fixture projects: one manifest family or lockfile format each.
const json = (v) => JSON.stringify(v, null, 2) + "\n";

export function scanProjects(tree) {
  const put = (path, text) => tree.set("scan-" + path, text);
  put("js-many/package.json", json({
    name: "many",
    dependencies: { react: "^19.0.0", next: "^15.0.0", zod: "^4.0.0", "drizzle-orm": "^0.40.0", hono: "^4.0.0", "@prisma/client": "^6.0.0", "@tanstack/react-query": "^5.0.0", tailwindcss: "^4.0.0", express: "^5.0.0", axios: "^1.0.0", lodash: "^4.0.0", vue: "^3.0.0", svelte: "^5.0.0", "@angular/core": "^19.0.0", zustand: "^5.0.0", "framer-motion": "^12.0.0", "some-unknown-pkg-xyz": "1.0.0", "@scope/unknown-thing": "1.0.0", reactt: "1.0.0" },
    devDependencies: { vitest: "^3.0.0", typescript: "^5.0.0", eslint: "^9.0.0", "@types/node": "^22.0.0", "@types/react": "^19.0.0", "react-dom": "^19.0.0" },
  }));
  put("js-cached/package.json", json({ dependencies: { react: "^19.0.0", next: "^15.0.0", zod: "^4.0.0", "drizzle-orm": "^0.40.0", hono: "^4.0.0", "@prisma/client": "^6.0.0" } }));
  put("js-unmatched/package.json", json({ dependencies: { "no-such-lib-aaa": "1.0.0", "no-such-lib-bbb": "1.0.0", "@x/no-such-lib-ccc": "1.0.0" } }));
  put("js-skipped/package.json", json({ devDependencies: { typescript: "^5.0.0", "@types/node": "^22.0.0" } }));
  put("js-bad/package.json", "{ not json");
  put("js-empty/package.json", json({ name: "empty" }));
  put("js-many-unmatched/package.json", json({ dependencies: Object.fromEntries(Array.from({ length: 14 }, (_, i) => ["zz-unknown-pkg-" + i, "1.0.0"])) }));
  put("lock-npm/package.json", json({ dependencies: { react: "^19.0.0", zod: "^4.0.0", next: "^15.0.0" } }));
  put("lock-npm/package-lock.json", json({ lockfileVersion: 3, packages: { "": { name: "x" }, "node_modules/react": { version: "19.1.0" }, "node_modules/zod": { version: "4.0.5" }, "node_modules/next": { version: "15.3.0" } } }));
  put("lock-npm-v1/package.json", json({ dependencies: { react: "^19.0.0", zod: "^4.0.0" } }));
  put("lock-npm-v1/package-lock.json", json({ lockfileVersion: 1, dependencies: { react: { version: "19.0.0" }, zod: { version: 4 } } }));
  put("lock-pnpm/package.json", json({ dependencies: { react: "^19.0.0", zod: "^4.0.0", next: "^15.0.0" } }));
  put("lock-pnpm/pnpm-lock.yaml", "lockfileVersion: '9.0'\npackages:\n  react@19.1.0:\n    resolution: {}\n  /zod@4.0.5:\n    resolution: {}\n  'next@15.3.0':\n    resolution: {}\n");
  put("lock-yarn/package.json", json({ dependencies: { react: "^19.0.0", zod: "^4.0.0" } }));
  put("lock-yarn/yarn.lock", 'react@^19.0.0:\n  version "19.1.0"\n  resolved "https://x"\n\nzod@^4.0.0:\n  version "4.0.5"\n');
  put("lock-cargo/Cargo.toml", '[package]\nname = "x"\nversion = "0.1.0"\n\n[dependencies]\ntokio = { version = "1", features = ["full"] }\nserde = "1"\naxum = "0.8"\n\n[dev-dependencies]\ntempfile = "3"\n');
  put("lock-cargo/Cargo.lock", '[[package]]\nname = "tokio"\nversion = "1.40.0"\n\n[[package]]\nname = "serde"\nversion = "1.0.210"\n\n[[package]]\nname = "axum"\nversion = "0.8.1"\n');
  put("lock-poetry/pyproject.toml", '[tool.poetry]\nname = "x"\n\n[tool.poetry.dependencies]\npython = "^3.12"\nfastapi = "^0.115"\npandas = "^2.2"\nrequests = "^2"\n');
  put("lock-poetry/poetry.lock", '[[package]]\nname = "fastapi"\nversion = "0.115.2"\n\n[[package]]\nname = "pandas"\nversion = "2.2.3"\n');
  put("lock-uv/pyproject.toml", '[project]\nname = "x"\ndependencies = ["fastapi>=0.115", "requests==2.32.3", "pandas"]\n');
  put("lock-uv/uv.lock", '[[package]]\nname = "fastapi"\nversion = "0.115.6"\n\n[[package]]\nname = "requests"\nversion = "2.32.3"\n');
  put("lock-go/go.mod", "module x\n\ngo 1.23\n\nrequire (\n\tgithub.com/gin-gonic/gin v1.10.0\n\tgithub.com/stretchr/testify v1.9.0\n)\n");
  put("lock-go/go.sum", "github.com/gin-gonic/gin v1.10.0 h1:abc=\ngithub.com/gin-gonic/gin v1.10.0/go.mod h1:abc=\ngithub.com/stretchr/testify v1.9.0 h1:abc=\n");
  put("py/requirements.txt", "pandas==2.2.3\nrequests>=2.30\nfastapi\nnumpy~=2.0\n# comment\n-r other.txt\nflask[async]==3.0.0 ; python_version > '3.8'\nunknown-py-pkg-zz\n");
  put("py/pyproject.toml", '[project]\nname = "x"\ndependencies = ["django>=5", "pydantic"]\n');
  put("rust/Cargo.toml", '[package]\nname = "x"\n\n[dependencies]\ntokio = "1"\nserde = { version = "1", features = ["derive"] }\nclap = "4"\nreqwest = "0.12"\n');
  put("go/go.mod", "module example.com/x\n\ngo 1.23\n\nrequire github.com/gin-gonic/gin v1.10.0\nrequire github.com/spf13/cobra v1.8.0\n");
  put("php/composer.json", json({ require: { php: "^8.2", "laravel/framework": "^11.0", "symfony/console": "^7.0" }, "require-dev": { "phpunit/phpunit": "^11" } }));
  put("ruby/Gemfile", "source 'https://rubygems.org'\ngem 'rails', '~> 8.0'\ngem 'rspec'\ngem \"sinatra\"\n");
  put("java/pom.xml", "<project><dependencies><dependency><groupId>org.springframework.boot</groupId><artifactId>spring-boot-starter-web</artifactId></dependency><dependency><groupId>junit</groupId><artifactId>junit</artifactId></dependency></dependencies></project>\n");
  put("gradle/build.gradle", "dependencies {\n  implementation 'org.springframework.boot:spring-boot-starter-web:3.3.0'\n  testImplementation 'junit:junit:4.13'\n}\n");
  put("gradle/build.gradle.kts", 'dependencies {\n  implementation("io.ktor:ktor-server-core:3.0.0")\n}\n');
  put("dart/pubspec.yaml", "name: x\ndependencies:\n  flutter:\n    sdk: flutter\n  riverpod: ^2.5.0\n  dio: ^5.0.0\ndev_dependencies:\n  test: ^1.0.0\n");
  put("deno/deno.json", json({ imports: { hono: "npm:hono@^4.0.0", "@std/assert": "jsr:@std/assert@1" } }));
  put("deno/deno.jsonc", json({ imports: { zod: "npm:zod@^4" } }));
  put("notebook/analysis.ipynb", json({ nbformat: 4, metadata: { kernelspec: { language: "python" } }, cells: [{ cell_type: "code", source: ["%pip install pandas requests\n", "import numpy as np\n", "import fastapi\n"] }, { cell_type: "markdown", source: "x" }] }));
  put("notebook/second.ipynb", json({ nbformat: 4, metadata: {}, cells: [{ cell_type: "code", source: "import requests\nfrom pandas import DataFrame\n" }] }));
  put("multi/package.json", json({ dependencies: { react: "^19.0.0" } }));
  put("multi/requirements.txt", "pandas\nrequests\n");
  put("multi/Cargo.toml", '[dependencies]\ntokio = "1"\n');
  put("multi/go.mod", "module x\nrequire github.com/gin-gonic/gin v1.10.0\n");
}
