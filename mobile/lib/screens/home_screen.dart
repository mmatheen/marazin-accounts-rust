import 'package:material_ui/material_ui.dart';

import '../src/api.dart';
import 'approvals_screen.dart';
import 'dashboard_screen.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key, required this.client, required this.onSignOut});

  final ApiClient client;
  final VoidCallback onSignOut;

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  int _tab = 0;

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      appBar: AppBar(
        title: Text(_tab == 0 ? 'Dashboard' : 'Approvals'),
        actions: [
          IconButton(
            tooltip: 'Sign out',
            icon: const Icon(Icons.logout),
            onPressed: widget.onSignOut,
          ),
        ],
      ),
      body: IndexedStack(
        index: _tab,
        children: [
          DashboardScreen(client: widget.client, onUnauthorised: widget.onSignOut),
          ApprovalsScreen(client: widget.client, onUnauthorised: widget.onSignOut),
        ],
      ),
      bottomNavigationBar: NavigationBar(
        selectedIndex: _tab,
        onDestinationSelected: (tab) => setState(() => _tab = tab),
        destinations: const [
          NavigationDestination(icon: Icon(Icons.insights_outlined), label: 'Dashboard'),
          NavigationDestination(icon: Icon(Icons.task_alt), label: 'Approvals'),
        ],
      ),
    );
  }
}
