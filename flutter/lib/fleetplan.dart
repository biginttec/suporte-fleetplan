// Código de atendimento do Suporte Fleetplan. A trava de verdade fica no Rust
// (src/fleetplan.rs), que recusa a conexão; aqui é a tela.
import 'package:flutter/material.dart';
import 'package:flutter/services.dart';
import 'package:flutter_hbb/common.dart';
import 'package:flutter_hbb/models/platform_model.dart';
import 'package:get/get.dart';

final bool fleetplanExigeCodigo =
    bind.mainGetCommonSync(key: 'fleetplan-exige-codigo') == 'Y';
final RxBool _liberado =
    (bind.mainGetCommonSync(key: 'fleetplan-bloqueado') != 'Y').obs;

/// Lê o Rx antes de tudo: dentro de um Obx, é o que o faz redesenhar.
bool fleetplanBloqueado() {
  final liberado = _liberado.value;
  return fleetplanExigeCodigo && !liberado;
}

const _evento = 'fleetplan-liberar';

class CodigoAtendimento extends StatefulWidget {
  /// Chamado quando a altura muda: a janela acompanha o conteúdo.
  final VoidCallback aoMudar;
  const CodigoAtendimento({Key? key, required this.aoMudar}) : super(key: key);

  @override
  State<CodigoAtendimento> createState() => _CodigoAtendimentoState();
}

class _CodigoAtendimentoState extends State<CodigoAtendimento> {
  final _campo = TextEditingController();
  bool _conferindo = false;
  String _erro = '';

  @override
  void initState() {
    super.initState();
    platformFFI.registerEventHandler(_evento, _evento, (evt) async {
      final resultado = '${evt['resultado']}';
      if (resultado == 'ok') _liberado.value = true;
      if (!mounted) return;
      setState(() {
        _conferindo = false;
        _erro = _mensagem(resultado);
      });
      _avisarMudanca();
    }, replace: true);
  }

  @override
  void dispose() {
    platformFFI.unregisterEventHandler(_evento, _evento);
    _campo.dispose();
    super.dispose();
  }

  String _mensagem(String resultado) {
    switch (resultado) {
      case 'ok':
        return '';
      case 'codigo':
        return translate('Código inválido ou vencido. Confira na tela de Suporte.');
      case 'tentativas':
        return translate('Muitas tentativas. Aguarde alguns minutos.');
      default:
        return translate(
            'Não foi possível falar com o FleetPlan. Confira a internet e tente de novo.');
    }
  }

  void _avisarMudanca() =>
      WidgetsBinding.instance.addPostFrameCallback((_) => widget.aoMudar());

  void _confirmar() {
    if (_conferindo) return;
    if (_campo.text.length != 6) {
      setState(() => _erro = translate('Digite os 6 números do código.'));
      _avisarMudanca();
      return;
    }
    setState(() {
      _conferindo = true;
      _erro = '';
    });
    bind.mainSetCommon(key: _evento, value: _campo.text);
  }

  @override
  Widget build(BuildContext context) {
    final corTexto = Theme.of(context).textTheme.titleLarge?.color;
    return Container(
      margin: const EdgeInsets.only(left: 20, right: 16, bottom: 13),
      padding: const EdgeInsets.only(left: 7),
      decoration: const BoxDecoration(
          border: Border(left: BorderSide(width: 2, color: MyTheme.accent))),
      child: Obx(() => fleetplanBloqueado()
          ? _pedir(corTexto)
          : Row(children: [
              const Icon(Icons.verified_user_outlined,
                  size: 20, color: Color.fromARGB(255, 50, 190, 166)),
              const SizedBox(width: 8),
              Expanded(
                  child: Text(translate('Código confirmado'),
                      style: const TextStyle(
                          fontSize: 14, fontWeight: FontWeight.w600))),
            ])),
    );
  }

  Widget _pedir(Color? corTexto) {
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(translate('Código de atendimento'),
            style: const TextStyle(fontSize: 14, fontWeight: FontWeight.w600)),
        const SizedBox(height: 6),
        Row(children: [
          Expanded(
            child: TextField(
              controller: _campo,
              enabled: !_conferindo,
              keyboardType: TextInputType.number,
              inputFormatters: [
                FilteringTextInputFormatter.digitsOnly,
                LengthLimitingTextInputFormatter(6),
              ],
              onSubmitted: (_) => _confirmar(),
              style: const TextStyle(
                  fontSize: 20, fontWeight: FontWeight.w600, letterSpacing: 3),
              decoration: const InputDecoration(
                hintText: '000000',
                isDense: true,
                contentPadding:
                    EdgeInsets.symmetric(horizontal: 10, vertical: 10),
              ),
            ),
          ),
          const SizedBox(width: 6),
          SizedBox(
            width: 44,
            height: 42,
            child: ElevatedButton(
              onPressed: _conferindo ? null : _confirmar,
              style: ElevatedButton.styleFrom(padding: EdgeInsets.zero),
              child: _conferindo
                  ? const SizedBox(
                      width: 16,
                      height: 16,
                      child: CircularProgressIndicator(strokeWidth: 2))
                  : Tooltip(
                      message: translate('Confirmar código'),
                      child: const Icon(Icons.arrow_forward, size: 20)),
            ),
          ),
        ]),
        const SizedBox(height: 6),
        Text(
          _erro.isNotEmpty
              ? _erro
              : translate('Está no FleetPlan, no menu Suporte.'),
          style: TextStyle(
              fontSize: 12,
              color: _erro.isNotEmpty
                  ? const Color.fromARGB(255, 201, 42, 42)
                  : corTexto?.withOpacity(0.6)),
        ),
      ],
    );
  }
}
