# Bonuses System

## Tech to use:
* Blockchain
    - Rust + Anchor framework
    - cargo + solana
    - SPL como standart token de solana
* FrontEnd
    - frontend Nextjs + React LAtest versions
    - Typescript
    - Tailwind 3.0 stable
* Database
    - Mysql localhost:3306 databaseuser Admin&1234567

* Wallets
    - Phantom Wallet para interactuar con solana
    - wallet adapter Libreria de integracion
 
## Funcionalidades Generales.
cargo y solana cli ya estan instalados.
utilizar anchor como framework de solana.
se utilizara solanta test validator.
Se debera tener un stable coins.
crear bonos.
listar bonos.
comprar bonos.
pagar cupones con intereses.
restrear todas las transacciones.
manejo de errores.
mantener codestandarst

## Estructura
Un usuario con un navegador através de la phantom wallet firma transacciones e interactuar con el frontend.

1. Estructura Frontend
* Paginas 
    - / (home)
    - /token (lista de tokens)
    - /create-token (crear stablecoin o bono)
    - /my-bonds (historial y balance)
    - /faucet (obtener sol y tokens)

* Componentes
    - Header (navegacion)
    - WalletButon (conexion de wallet)

* Librerias de clientes
    - Solana-client.ts (funciones generales)
    - anchor-bond-client (clientes del programador anchor)

Entonces el frontend se comunica con la base de datos por medio del Apirest (next.js)
* mysql 
    - Collectiones (tokens, Compradores de bonos, comparas, pagos de cupones)
    - Propositos (metadatos, busquedas rapidas, historial, relaciones)

Y el frontend tambien enviara las transaciones a Solana Blockchain

* Solana Blockchain
    - Progama anchor
    - Instrucciones (initialize_listing, purchase_bonds, cancel listing, update price, add bonds to list)
    - cuentas(PDAS) (bondlisting, escrow)
    - spl tokens (stablecoins bonds)


## Flujo de Datos
1. usuario -> wallet(phantom) -> frontend
2. Frontend -> Programa Solana (transaccion)
3. Programa Solana -> Procesa y Emite eventos
4. Frontend -> Api Backend -> mysql (guarda metadatos)
5. mysql <- Frontend <- Usuario (ver historial)





