import eslintReact from '@eslint-react/eslint-plugin';
import js from '@eslint/js';
import eslintConfigPrettier from 'eslint-config-prettier';
import { defineConfig } from 'eslint/config';
import globals from 'globals';
import tseslint from 'typescript-eslint';

export default defineConfig([
    { ignores: ['crochet-rs/pkg', 'eslint.config.ts'] },
    {
        files: ['**/*.{js,mjs,cjs,ts,mts,cts,jsx,tsx}'],
        plugins: { js },
        extends: ['js/recommended'],
        languageOptions: {
            globals: globals.browser,
            parserOptions: {
                projectService: true,
            },
        },
    },
    tseslint.configs.recommendedTypeChecked,
    eslintReact.configs['recommended-typescript'],
    {
        rules: {
            '@typescript-eslint/no-unused-vars': [
                'warn',
                {
                    args: 'all',
                    argsIgnorePattern: '^_',
                    caughtErrors: 'all',
                    caughtErrorsIgnorePattern: '^_',
                    destructuredArrayIgnorePattern: '^_',
                    varsIgnorePattern: '^_',
                    ignoreRestSiblings: false,
                },
            ],
            '@typescript-eslint/strict-boolean-expressions': [
                'error',
                {
                    allowAny: false,
                    allowNumber: false,
                    allowNullableNumber: false,
                    allowString: true,
                    allowNullableString: true,
                    allowNullableBoolean: true,
                    allowNullableObject: true,
                    allowNullableEnum: false,
                },
            ],
            'no-console': 'warn',
            eqeqeq: ['error', 'always'],
        },
    },
    eslintConfigPrettier,
]);
