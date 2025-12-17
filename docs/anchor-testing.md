# Anchor Program Testing Guide

This guide explains how to test the Solana Bonds Anchor program.

## Prerequisites

Before testing, ensure you have the following installed:

- **Node.js** (v18 or higher)
- **Rust** (latest stable version)
- **Solana CLI** (v1.18 or higher)
- **Anchor** (v0.30.1 or higher)
- **Yarn** or **npm**

## Setup

### 1. Install Dependencies

```bash
npm install
```

### 2. Build the Anchor Program

```bash
anchor build
```

This command will:
- Compile the Rust program
- Generate the IDL (Interface Definition Language) file
- Create TypeScript types in `target/types/`

### 3. Start Local Validator

In a separate terminal, start a local Solana validator:

```bash
npm run solana:validator
```

Or manually:

```bash
solana-test-validator
```

Wait for the validator to fully start (you'll see "Ledger location" message).

### 4. Deploy the Program

Deploy the program to the local validator:

```bash
anchor deploy
```

Or use the npm script:

```bash
npm run anchor:deploy
```

### 5. Run Tests

Execute the test suite:

```bash
anchor test
```

Or use the npm script:

```bash
npm run anchor:test
```

## Test Structure

The test file is located at `programs/sol-bonds/tests/sol-bonds.ts` and includes the following test cases:

### 1. Program Initialization Test
- Tests the basic `initialize()` function
- Verifies the program can be called successfully

### 2. Bond Listing Initialization Test
- Creates a new bond listing
- Tests with valid parameters:
  - Price per bond
  - Total quantity
  - Face value
  - Coupon rate (in basis points)
  - Maturity date
- Verifies the listing account is created correctly

### 3. Price Update Test
- Updates the price of an existing listing
- Verifies only the seller can update their listing
- Checks the price is updated correctly

### 4. Add Bonds to Listing Test
- Adds additional bonds to an existing listing
- Verifies the total and available quantities are updated

### 5. Purchase Bonds Test
- Tests purchasing bonds from a listing
- Verifies:
  - Stablecoins are transferred to escrow
  - Bonds are transferred to buyer
  - Listing quantities are updated
  - Escrow account is created/updated

### 6. Cancel Listing Test
- Tests cancelling a bond listing
- Verifies only the seller can cancel
- Checks listing status is updated to cancelled

## Test Configuration

The test configuration is in `Anchor.toml`:

```toml
[test]
startup_wait = 10000  # Wait 10 seconds for validator to start

[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 1000000 tests/**/*.ts"
```

## Understanding Test Output

When you run `anchor test`, you'll see:

1. **Validator startup**: The local validator starts automatically
2. **Program deployment**: The program is deployed to the validator
3. **Test execution**: Each test case runs and shows:
   - Transaction signatures
   - Console logs from the program
   - Test results (pass/fail)

### Example Output

```
sol-bonds
  ✓ Initializes the program (1234ms)
  ✓ Initializes a bond listing (2345ms)
  ✓ Updates listing price (1234ms)
  ✓ Adds bonds to listing (1234ms)
  ✓ Purchases bonds from listing (2345ms)
  ✓ Cancels a listing (1234ms)

  6 passing (15s)
```

## Troubleshooting

### Common Issues

#### 1. Validator Not Running
**Error**: `Connection refused` or `Failed to get recent blockhash`

**Solution**: Ensure the local validator is running:
```bash
solana-test-validator
```

#### 2. Program Not Deployed
**Error**: `Program account does not exist`

**Solution**: Deploy the program first:
```bash
anchor deploy
```

#### 3. Insufficient Funds
**Error**: `Insufficient funds` or `Insufficient lamports`

**Solution**: Request an airdrop:
```bash
solana airdrop 2 <your-wallet-address>
```

#### 4. Type Errors
**Error**: TypeScript compilation errors

**Solution**: Rebuild the program to regenerate types:
```bash
anchor build
```

#### 5. Test Timeout
**Error**: `Test timeout exceeded`

**Solution**: Increase the timeout in `Anchor.toml`:
```toml
[scripts]
test = "yarn run ts-mocha -p ./tsconfig.json -t 2000000 tests/**/*.ts"
```

## Manual Testing

You can also test the program manually using the Solana CLI or a wallet:

### 1. Get Program ID

```bash
solana address -k target/deploy/sol_bonds-keypair.json
```

### 2. View Program Account

```bash
solana account <program-id>
```

### 3. View Listing Account

```bash
solana account <listing-pda-address>
```

## Testing Best Practices

1. **Isolated Tests**: Each test should be independent and not rely on previous tests
2. **Clean State**: Use `before` hooks to set up test accounts and tokens
3. **Assertions**: Always verify the expected state after each operation
4. **Error Cases**: Test both success and failure scenarios
5. **Edge Cases**: Test boundary conditions (zero amounts, max values, etc.)

## Continuous Integration

To run tests in CI/CD:

```bash
# Install dependencies
npm install

# Build the program
anchor build

# Run tests (validator starts automatically)
anchor test --skip-local-validator
```

## Additional Resources

- [Anchor Documentation](https://www.anchor-lang.com/)
- [Solana Cookbook](https://solanacookbook.com/)
- [Anchor Testing Guide](https://www.anchor-lang.com/docs/testing)

## Next Steps

After testing:

1. Review test coverage and add more test cases if needed
2. Test error scenarios and edge cases
3. Test with different parameter combinations
4. Consider integration tests with the frontend
5. Set up automated testing in CI/CD pipeline

