# Phase 1: Incidencias y Problemas Resueltos

Este documento detalla todos los problemas encontrados y resueltos durante la Fase 1 del proyecto Solana Bonds.

## Resumen de Incidencias

**Total de incidencias resueltas:** 8  
**Severidad:** Media-Baja (todos fueron problemas de configuración)  
**Estado:** ✅ Todas resueltas

---

## Incidencia #1: Creación de Next.js en directorio existente

### Problema
Al intentar inicializar Next.js con `create-next-app`, el comando falló porque el directorio ya contenía archivos (Anchor.toml, programas, etc.).

### Error
```
The directory solana-bonos contains files that could conflict
```

### Solución
Se creó manualmente la estructura completa de Next.js:
- `package.json` con todas las dependencias
- `tsconfig.json` configurado
- `next.config.js` con configuración de webpack
- `tailwind.config.ts` y `postcss.config.js`
- Estructura de directorios `app/`
- Archivos base (`layout.tsx`, `page.tsx`, `globals.css`)

### Archivos afectados
- `package.json`
- `tsconfig.json`
- `next.config.js`
- `tailwind.config.ts`
- `postcss.config.js`
- `app/` (todos los archivos)

---

## Incidencia #2: Actualización de Next.js 14 a 16 y React 18 a 19

### Problema
El proyecto necesitaba actualizarse a Next.js 16 y React 19, pero había conflictos de dependencias con ESLint.

### Error
```
npm error ERESOLVE unable to resolve dependency tree
npm error peer eslint@">=9.0.0" from eslint-config-next@16.0.10
npm error Found: eslint@8.57.1
```

### Solución
1. Actualizado ESLint de versión 8 a versión 9
2. Actualizado `eslint-config-next` a versión 16
3. Actualizado React y React DOM a versión 19
4. Actualizado tipos de React (`@types/react`, `@types/react-dom`)

### Archivos afectados
- `package.json`

---

## Incidencia #3: Next.js 16 con Turbopack y configuración Webpack

### Problema
Next.js 16 usa Turbopack por defecto, pero el proyecto tiene configuración de webpack para compatibilidad con Solana. El build fallaba.

### Error
```
ERROR: This build is using Turbopack, with a `webpack` config and no `turbopack` config.
```

### Solución
1. Agregado flag `--webpack` a los scripts de `dev` y `build` en `package.json`
2. Configurado `next.config.js` para usar webpack explícitamente
3. Actualizado documentación

### Archivos afectados
- `package.json`
- `next.config.js`

---

## Incidencia #4: Archivos de prueba de Anchor incluidos en build de Next.js

### Problema
TypeScript intentaba compilar los archivos de prueba de Anchor (`programs/sol-bonds/tests/`), causando errores porque el IDL no estaba construido.

### Error
```
Type error: Cannot find module '../target/types/sol_bonds' or its corresponding type declarations.
```

### Solución
Actualizado `tsconfig.json` para excluir:
- `programs/**/tests/**`
- `programs/**/target/**`

### Archivos afectados
- `tsconfig.json`

---

## Incidencia #5: Import del IDL de Anchor en cliente

### Problema
El archivo `lib/anchor-bond-client.ts` intentaba importar el IDL que aún no existía (se genera después de `anchor build`).

### Error
```
Type error: Cannot find module '../programs/sol-bonds/target/idl/sol_bonds.json'
```

### Solución
1. Cambiado el import estático a un `require` dinámico con try-catch
2. Agregado manejo de errores informativo
3. Corregido el orden de parámetros del constructor `Program`

### Archivos afectados
- `lib/anchor-bond-client.ts`

---

## Incidencia #6: Falta de archivo .env.example

### Problema
No existía un archivo `.env.example` para guiar la configuración de variables de entorno.

### Solución
Creado archivo `.env.example` completo con:
- Todas las variables de entorno necesarias
- Valores por defecto para desarrollo local
- Comentarios explicativos
- Secciones organizadas
- Notas sobre producción

### Archivos afectados
- `.env.example` (nuevo)
- `README.md` (actualizado)
- `scripts/setup-env.sh` (actualizado)

---

## Incidencia #7: Configuración del Solana Test Validator

### Problema
El script `start-validator.sh` tenía errores en la configuración:
1. El flag `--url` se usaba incorrectamente (intentaba clonar desde localhost que no existe)
2. Faltaba el flag `--ledger` que es requerido
3. El comando `solana config set` necesitaba la URL completa

### Errores
```
error: The following required arguments were not provided:
    --url <URL_OR_MONIKER>
```

```
error: clone_accounts failed: Failed to fetch: error sending request for url (http://localhost:8899/)
```

### Solución
1. Agregado flag `--ledger test-ledger` (requerido)
2. Cambiado `--url` a `https://api.devnet.solana.com` para clonar cuentas desde devnet
3. Actualizado `solana config set` para usar URL completa: `http://localhost:8899`
4. Agregados comentarios explicativos en el script

### Archivos afectados
- `scripts/start-validator.sh`
- `scripts/setup-solana.sh`
- `docs/solana-setup.md`

---

## Incidencia #8: Wallet de Solana no existe para airdrop

### Problema
El comando `npm run solana:airdrop` fallaba porque el archivo `id.json` (wallet de Solana) no existía.

### Error
```
Error: Dynamic program error: No default signer found, run "solana-keygen new -o /Users/irvingsanchez/.config/solana/id.json" to create a new one
```

### Solución
Creado script `scripts/airdrop.sh` que:
1. Verifica si el wallet existe
2. Crea el wallet automáticamente si no existe
3. Configura Solana para localnet
4. Verifica si el validator está corriendo
5. Muestra balance antes y después del airdrop
6. Maneja errores apropiadamente

### Archivos afectados
- `scripts/airdrop.sh` (nuevo)
- `package.json` (actualizado script `solana:airdrop`)

---

## Lecciones Aprendidas

### 1. Configuración de Next.js 16
- Next.js 16 usa Turbopack por defecto
- Para usar webpack, se debe especificar explícitamente con `--webpack`
- La configuración de webpack sigue siendo necesaria para compatibilidad con Solana

### 2. Solana Test Validator
- El flag `--url` en `solana-test-validator` es para clonar cuentas desde otra red, no para configurar el RPC
- El flag `--ledger` es obligatorio
- Se debe usar devnet/mainnet para clonar cuentas, no localhost

### 3. Gestión de Dependencias
- Siempre verificar compatibilidad de versiones peer dependencies
- ESLint 9 es requerido para Next.js 16
- React 19 es compatible hacia atrás pero requiere actualización de tipos

### 4. Estructura de Proyecto
- Excluir archivos de prueba y build de Anchor del compilador de TypeScript
- Usar imports dinámicos para archivos que se generan en tiempo de build
- Crear archivos `.example` para guiar la configuración

### 5. Scripts de Automatización
- Los scripts deben verificar precondiciones (wallet existe, validator corriendo, etc.)
- Proporcionar mensajes de error claros y acciones sugeridas
- Automatizar tareas repetitivas (crear wallet, configurar entorno)

---

## Checklist de Verificación Final

- ✅ Next.js 16 configurado y funcionando
- ✅ React 19 instalado y funcionando
- ✅ TypeScript compilando sin errores
- ✅ Tailwind CSS configurado
- ✅ Base de datos schema creado
- ✅ Scripts de setup funcionando
- ✅ Solana test validator configurado
- ✅ Wallet de Solana creado
- ✅ Airdrop funcionando
- ✅ Variables de entorno documentadas
- ✅ Documentación completa

---

## Estado Final

**Fase 1: ✅ COMPLETADA**

Todos los problemas han sido resueltos y el proyecto está listo para la Fase 2: Desarrollo del Programa Anchor.

---

## Referencias

- [Next.js 16 Upgrade Guide](https://nextjs.org/docs/app/guides/upgrading/version-16)
- [React 19 Release Notes](https://react.dev/blog/2024/04/25/react-19)
- [Solana Test Validator Documentation](https://docs.solana.com/developing/test-validator)
- [Anchor Framework Documentation](https://www.anchor-lang.com/)

