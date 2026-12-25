#!/bin/bash
# Ajuda (basics): /help sozinho mostra os assuntos em portugues, com o /claim ajuda. O /help <comando>
# e o /help <pagina> continuam sendo os do Pumpkin, e help-text = [] no config volta para a lista dele.
source "$(dirname "$0")/lib.sh"
servidor basics claims
bot Ana "wait 6; cmd help; wait 2; chat passo-1; wait 1; cmd help claim; wait 2; chat passo-2; wait 1; cmd help 1; wait 2; chat passo-3; wait 1; cmd helpop oi; wait 2; chat passo-4; wait 20; quit"
espera() { for _ in $(seq 80); do grep -q "SENT $1" "$W/Ana.log" && return 0; sleep 0.5; done; return 1; }
trecho() { awk -v de="SENT $1" -v ate="SENT $2" '$0==de{p=1} $0==ate{p=0} p' "$W/Ana.log"; }
mostra() { trecho "$1" "$2" | grep -q -- "$3"; }
confere "o roteiro foi ate o fim" espera passo-4
confere "/help mostra o /claim ajuda" mostra /help passo-1 "Proteger sua base: /claim ajuda"
confere "/help mostra o /kit" mostra /help passo-1 "Itens iniciais: /kit starter"
confere "/help mostra como ver a lista completa" mostra /help passo-1 "/help 1"
confere "/help nao mostra a lista do Pumpkin" nao mostra /help passo-1 "Page 1/"
confere "/help claim explica o comando" mostra "/help claim" passo-2 "Protege a sua base"
confere "/help 1 mostra a lista do Pumpkin" mostra "/help 1" passo-3 "Page 1/"
confere "/helpop chega na equipe" mostra "/helpop oi" passo-4 "Enviado para a equipe"
confere "/helpop nao vira o /help" nao mostra "/helpop oi" passo-4 "Ajuda do servidor"
fim
