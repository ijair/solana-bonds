#!/bin/bash

# Database setup script for Solana Bonds

echo "Setting up MySQL database..."

# Load environment variables
if [ -f .env.local ]; then
    export $(cat .env.local | grep -v '^#' | xargs)
fi

# Default values if not set
DB_HOST=${DATABASE_HOST:-localhost}
DB_PORT=${DATABASE_PORT:-3306}
DB_USER=${DATABASE_USER:-databaseuser}
DB_PASSWORD=${DATABASE_PASSWORD:-Admin&1234567}
DB_NAME=${DATABASE_NAME:-sol_bonds}

echo "Creating database and schema..."
mysql -h $DB_HOST -P $DB_PORT -u $DB_USER -p"$DB_PASSWORD" < database/schema.sql

if [ $? -eq 0 ]; then
    echo "Database setup completed successfully!"
else
    echo "Database setup failed. Please check your MySQL credentials."
    exit 1
fi

